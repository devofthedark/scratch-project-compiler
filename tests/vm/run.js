// Compiles each program in programs/, runs it in Scratch's own VM, and checks its variables.
//
//   npm install --ignore-scripts && npm test [name...]
//
// Comments in a program say what to expect:
//   // expect: name = value, sprite.name = value     (also sprite.x, sprite.y and sprite.pen)
//                                                    text and bool variables are compared as text
//                                                    `shown` lists what is on the stage, such as score 5, cat: hp 3
//                                                    or items [1 2], in alphabetical order with | between them
//                                                    `cloud` lists what is sent to Scratch's servers, such as ☁ best 5
//                                                    `played` lists the sounds: a name when it starts, /name at its end
//   // sounds: a.wav, sprite/b.mp3                  sound files to create
//   // costumes: a.svg, sprite/b.svg              costume or backdrop files to create
//   // answers: "a", "b"                            typed in when a sprite asks something
//   // actions: flag, wait, key a                   what to do instead of only clicking the green flag (see vm.js)
//   // prints: a line                            what is printed, with a comment for each line, from the first to the last
//   // options: --debug                          for `spc build`
//   //// sprite NAME                                 the rest of the file is this sprite's script
//   //// file PATH                                   the rest of the file is this one, for `import`
'use strict';
const {execFileSync} = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const {runProject} = require('./vm');

const root = path.join(__dirname, '..', '..');
const spc = path.join(root, 'target', 'debug', 'spc');
const programs = path.join(__dirname, 'programs');

function compile(source) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'spc-vm-'));
    const run = (...args) => execFileSync(spc, args, {cwd: dir, stdio: 'pipe'});
    const [stage, ...parts] = source.split(/^\/\/\/\/ (?=(?:sprite|file) )/m);
    run('new');
    fs.writeFileSync(path.join(dir, 'script.spc'), stage);
    for (const part of parts) {
        const end = part.indexOf('\n');
        const [, kind, name] = part.slice(0, end).trim().match(/^(\w+) (.*)$/);
        if (kind === 'sprite') run('sprite', 'new', name);
        const file = path.join(dir, kind === 'sprite' ? path.join(name, 'script.spc') : name);
        fs.mkdirSync(path.dirname(file), {recursive: true});
        fs.writeFileSync(file, part.slice(end));
    }
    const files = kind => (source.match(new RegExp(`^// ${kind}: (.*)$`, 'm')) || ['', ''])[1].split(',').map(s => s.trim()).filter(Boolean);
    for (const file of files('costumes')) {
        const data = `<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><title>${file}</title></svg>`;
        fs.writeFileSync(path.join(dir, path.dirname(file), 'costumes', path.basename(file)), data);
    }
    for (const file of files('sounds')) {
        // Different contents for each, because Scratch keeps equal files once.
        const data = file.endsWith('.mp3') ? `ID3${file}` : `RIFF    WAVE${file}`;
        fs.writeFileSync(path.join(dir, path.dirname(file), 'sounds', path.basename(file)), data);
    }
    const options = (source.match(/^\/\/ options: (.*)$/m) || ['', ''])[1].split(' ').filter(Boolean);
    run('build', ...options);
    return dir;
}

async function check(name) {
    const source = fs.readFileSync(path.join(programs, `${name}.spc`), 'utf8');
    const expected = source.match(/^\/\/ expect: (.*)$/m)[1].split(',').map(item => item.split('=').map(s => s.trim()));
    const answers = JSON.parse(`[${(source.match(/^\/\/ answers: (.*)$/m) || ['', ''])[1]}]`);
    const actions = (source.match(/^\/\/ actions: (.*)$/m) || ['', 'flag'])[1].split(',').map(s => s.trim());
    const dir = compile(source);
    const targets = await runProject(path.join(dir, 'project.sb3'), answers, actions);
    fs.rmSync(dir, {recursive: true});
    const problems = [];
    for (const [what, value] of expected) {
        const [variable, sprite = 'Stage'] = what.split('.').reverse();
        const target = targets[sprite];
        const list = Object.hasOwn(target.lists, variable) && target.lists[variable];
        const found = list ? list.join('|') : variable in target.variables ? target.variables[variable] : target[variable];
        if (String(found) !== value && !(Math.abs(Number(found) - Number(value)) < 1e-9)) problems.push(`${what} is ${found}, not ${value}`);
    }
    const prints = [...source.matchAll(/^\/\/ prints: (.*)$/gm)].map(([, line]) => line);
    const printed = (targets.Stage.lists['debug output'] || []).slice().reverse();
    for (let i = 0; prints.length && i < Math.max(prints.length, printed.length); i++) {
        if (prints[i] !== printed[i]) problems.push(`line ${i + 1} is ${printed[i]}, not ${prints[i]}`);
    }
    for (const [target, {lists}] of Object.entries(targets)) {
        for (const [list, items] of Object.entries(lists)) {
            if (/(^|\.)saved values$/.test(list) && items.length > 0) problems.push(`${target}: ${items.length} values left in ${list}`);
        }
    }
    return problems;
}

(async () => {
    execFileSync('cargo', ['build', '--quiet'], {cwd: root, stdio: 'inherit'});
    const all = fs.readdirSync(programs).filter(file => file.endsWith('.spc')).map(file => file.slice(0, -4));
    const chosen = process.argv.length > 2 ? process.argv.slice(2) : all;
    let failed = 0;
    for (const name of chosen) {
        const problems = await check(name).catch(e => [String((e.stderr && e.stderr.toString()) || e.stack || JSON.stringify(e))]);
        console.log(`${problems.length ? 'FAIL' : 'ok  '} ${name}`);
        for (const problem of problems) console.log(`       ${problem}`);
        failed += problems.length > 0;
    }
    console.log(`${chosen.length - failed} of ${chosen.length} programs passed`);
    process.exit(failed ? 1 : 0);
})();
