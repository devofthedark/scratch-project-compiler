//! Builds `project.sb3` from a project folder.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};
use serde_json::{Map, Value as Json, json};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::codegen::{self, BlockIds};
use crate::lower::{Program, Stage};
use crate::project::config::{self, CostumeConfig, ProjectConfig, SpriteConfig};
use crate::project::scaffold::write_atomic;
use crate::project::{
    CONFIG_FILE, COSTUMES_DIR, OUTPUT_FILE, SCRIPT_FILE, is_own_folder, is_reserved_name, require_project,
};
use crate::sema::Type;
use crate::syntax::lexer::decode;

const ROTATION_STYLES: [&str; 3] = ["all around", "left-right", "don't rotate"];

/// Compiles the project in `dir`. The output file is only touched once everything has succeeded.
pub fn build(dir: &Path) -> Result<(), String> {
    require_project(dir)?;
    let project: ProjectConfig = config::read(&dir.join(CONFIG_FILE))?;
    let mut builder = Builder { ids: BlockIds::default(), assets: Assets::default() };

    let (program, shared) = compile(dir, ".", SCRIPT_FILE, None)?;
    let taken =
        program.variables.iter().chain(&program.stack).map(|variable| variable.name.clone()).collect();
    let stage = Stage { shared, taken };
    let mut targets = vec![builder.stage(dir, &project, &program)?];

    let mut seen = BTreeSet::new();
    for name in &project.sprites {
        if is_reserved_name(name) {
            eprintln!("warning: skipping sprite \"{name}\": Scratch reserves that name");
            continue;
        }
        if !is_own_folder(name) {
            return Err(format!("{CONFIG_FILE} lists \"{name}\", which is not a sprite folder"));
        }
        if !seen.insert(name) {
            return Err(format!("{CONFIG_FILE} lists sprite \"{name}\" more than once"));
        }
        let folder = dir.join(name);
        let sprite: SpriteConfig = config::read(&folder.join(CONFIG_FILE))?;
        let (program, _) = compile(&folder, name, &format!("{name}/{SCRIPT_FILE}"), Some(&stage))?;
        targets.push(builder.sprite(&folder, name, &sprite, &program)?);
    }

    let json = json!({
        "targets": targets,
        "monitors": [],
        "extensions": [],
        "meta": {
            "semver": "3.0.0",
            "vm": "12.0.2-hotfix",
            "agent": concat!("Scratch Project Compiler ", env!("CARGO_PKG_VERSION")),
        },
    });
    let archive = builder.assets.archive(&json).map_err(|e| format!("cannot create {OUTPUT_FILE}: {e}"))?;
    write_atomic(&dir.join(OUTPUT_FILE), &archive)
}

fn compile(
    folder: &Path,
    name: &str,
    shown_path: &str,
    stage: Option<&Stage>,
) -> Result<(Program, BTreeMap<String, Type>), String> {
    let source = fs::read(folder.join(SCRIPT_FILE)).map_err(|e| format!("cannot read {shown_path}: {e}"))?;
    let source = decode(&source);
    crate::compile_script(&source, name, stage).map_err(|e| e.render(shown_path, &source))
}

struct Builder {
    ids: BlockIds,
    assets: Assets,
}

impl Builder {
    fn stage(&mut self, dir: &Path, project: &ProjectConfig, program: &Program) -> Result<Json, String> {
        let mut target =
            self.target(dir, "the stage", program, &project.costumes, &project.default_costume)?;
        target.extend(object(json!({
            "name": "Stage",
            "isStage": true,
            "volume": 100,
            "layerOrder": 0,
        })));
        Ok(target.into())
    }

    fn sprite(
        &mut self,
        dir: &Path,
        name: &str,
        sprite: &SpriteConfig,
        program: &Program,
    ) -> Result<Json, String> {
        // Scratch refuses to load a project with these, without saying why.
        if !ROTATION_STYLES.contains(&sprite.rotation_style.as_str()) {
            return Err(format!(
                "sprite \"{name}\": rotation_style must be one of \"{}\"",
                ROTATION_STYLES.join("\", \"")
            ));
        }
        if sprite.layer < 1 {
            return Err(format!("sprite \"{name}\": layer must be at least 1"));
        }
        let owner = format!("sprite \"{name}\"");
        let mut target = self.target(dir, &owner, program, &sprite.costumes, &sprite.default_costume)?;
        target.extend(object(json!({
            "name": name,
            "isStage": false,
            "volume": sprite.volume,
            "layerOrder": sprite.layer,
            "visible": sprite.visible,
            "x": sprite.starting_x,
            "y": sprite.starting_y,
            "size": sprite.size,
            "direction": sprite.starting_rotation,
            "draggable": sprite.draggable,
            "rotationStyle": sprite.rotation_style,
        })));
        Ok(target.into())
    }

    /// The parts that the stage and sprites have in common.
    fn target(
        &mut self,
        dir: &Path,
        owner: &str,
        program: &Program,
        configured: &BTreeMap<String, CostumeConfig>,
        default_costume: &str,
    ) -> Result<Map<String, Json>, String> {
        let costumes = find_costumes(&dir.join(COSTUMES_DIR), configured)?;
        let folder = dir.join(COSTUMES_DIR);
        let Some(current) = costumes.iter().position(|costume| costume.is_called(default_costume, &folder))
        else {
            let problem = if default_costume.is_empty() {
                "default_costume is not set".into()
            } else {
                format!("default_costume is \"{default_costume}\", but there is no such costume")
            };
            let names: Vec<_> = costumes.iter().map(|costume| format!("\"{}\"", costume.name)).collect();
            return Err(match names.is_empty() {
                true => format!("{owner}: {problem}; add an SVG picture to {}", folder.display()),
                false => format!("{owner}: {problem}; choose one of: {}", names.join(", ")),
            });
        };
        let mut entries = Vec::new();
        for Costume { name, path, config } in &costumes {
            let data = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            let id = self.assets.add(data, "svg");
            entries.push(json!({
                "assetId": id,
                "name": name,
                "md5ext": format!("{id}.svg"),
                "dataFormat": "svg",
                "rotationCenterX": config.pivot_x,
                "rotationCenterY": config.pivot_y,
            }));
        }
        let initial = |ty| match ty {
            Type::Num => json!(0),
            Type::Str => json!(""),
            Type::Bool => json!(false),
        };
        let variables: Map<String, Json> =
            program.variables.iter().map(|v| (v.id.clone(), json!([v.name, initial(v.ty)]))).collect();
        let lists: Map<String, Json> =
            program.stack.iter().map(|list| (list.id.clone(), json!([list.name, []]))).collect();
        Ok(object(json!({
            "variables": variables,
            "lists": lists,
            "broadcasts": {},
            "blocks": codegen::generate(program, &mut self.ids),
            "comments": {},
            "currentCostume": current,
            "costumes": entries,
            "sounds": [],
        })))
    }
}

struct Costume {
    name: String,
    path: PathBuf,
    config: CostumeConfig,
}

impl Costume {
    /// Lets the file system decide whether two spellings are the same file. Some ignore case, for example.
    fn is_called(&self, name: &str, dir: &Path) -> bool {
        let is_same_file = || {
            let named = fs::canonicalize(dir.join(format!("{name}.svg")));
            named.is_ok_and(|named| fs::canonicalize(&self.path).is_ok_and(|own| own == named))
        };
        self.name == name || is_same_file()
    }
}

/// Configured costumes first, then any other SVG in the folder. Both are in alphabetical order.
fn find_costumes(dir: &Path, configured: &BTreeMap<String, CostumeConfig>) -> Result<Vec<Costume>, String> {
    let problem = |e: std::io::Error| format!("cannot read {}: {e}", dir.display());
    let mut others = Vec::new();
    for entry in fs::read_dir(dir).map_err(problem)? {
        let path = entry.map_err(problem)?.path();
        let is_svg = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
        if is_svg && path.is_file() {
            let name = path.file_stem().and_then(|name| name.to_str());
            let name = name.ok_or_else(|| format!("{} is not valid UTF-8", path.display()))?.to_owned();
            others.push(Costume { name, path, config: CostumeConfig::default() });
        }
    }
    others.sort_by(|a, b| (&a.name, &a.path).cmp(&(&b.name, &b.path)));

    let mut costumes = Vec::new();
    for (name, config) in configured {
        let exact = others.iter().position(|costume| costume.name == *name);
        let Some(index) = exact.or_else(|| others.iter().position(|costume| costume.is_called(name, dir)))
        else {
            let path = dir.join(format!("{name}.svg"));
            return Err(format!(
                "{CONFIG_FILE} lists costume \"{name}\", but {} does not exist",
                path.display()
            ));
        };
        costumes.push(Costume { name: name.clone(), config: config.clone(), ..others.remove(index) });
    }
    costumes.append(&mut others);
    Ok(costumes)
}

fn object(json: Json) -> Map<String, Json> {
    match json {
        Json::Object(map) => map,
        other => unreachable!("{other} is not an object"),
    }
}

/// Files that go into the archive, named by their contents so that equal ones are stored once.
#[derive(Default)]
struct Assets(BTreeMap<String, Vec<u8>>);

impl Assets {
    fn add(&mut self, data: Vec<u8>, extension: &str) -> String {
        let id: String = Md5::digest(&data).iter().map(|byte| format!("{byte:02x}")).collect();
        self.0.insert(format!("{id}.{extension}"), data);
        id
    }

    fn archive(&self, project: &Json) -> zip::result::ZipResult<Vec<u8>> {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(Some(9));
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("project.json", options)?;
        zip.write_all(&config::pretty(project))?;
        for (name, data) in &self.0 {
            zip.start_file(name.as_str(), options)?;
            zip.write_all(data)?;
        }
        Ok(zip.finish()?.into_inner())
    }
}
