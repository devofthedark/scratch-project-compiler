//! Prepares PNG and JPG pictures the way the Scratch editor does when it imports one, and finds the middle of SVGs.

use std::borrow::Cow;
use std::io::Cursor;

use image::codecs::png::PngEncoder;
use image::metadata::Orientation;
use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, ImageResult, Rgba, RgbaImage,
};

/// Scratch draws up to two pixels for each step of the stage, which is 480 by 360 steps.
const STAGE: (u32, u32) = (480, 360);
const LARGEST: (u32, u32) = (2 * STAGE.0, 2 * STAGE.1);

/// The largest color profile to keep. They are usually a few kilobytes.
const MAX_PROFILE: usize = 1 << 20;

pub struct Picture {
    pub data: Vec<u8>,
    pub extension: &'static str,
    pub width: u32,
    pub height: u32,
    /// How many pixels are one step on the stage: 1 or 2, the only ones that Scratch knows.
    pub resolution: u32,
    /// The new width divided by the one in the file.
    pub scale: f64,
}

impl Picture {
    /// Goes by what is in the file, since many pictures from the web have the wrong extension.
    pub fn read(data: Vec<u8>) -> Result<Picture, String> {
        let (format, extension) = match image::guess_format(&data) {
            Ok(format @ ImageFormat::Png) => (format, "png"),
            Ok(format @ ImageFormat::Jpeg) => (format, "jpg"),
            _ => return Err("is not a PNG or JPG picture".into()),
        };
        Self::prepare(data, format, extension).map_err(|e| format!("cannot be read ({e})"))
    }

    fn prepare(data: Vec<u8>, format: ImageFormat, extension: &'static str) -> ImageResult<Picture> {
        let mut decoder = ImageReader::with_format(Cursor::new(&data[..]), format).into_decoder()?;
        let (width, height) = decoder.dimensions();
        // Damaged extra information is no reason to refuse the picture.
        let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
        let fits = |(width, height), largest: (u32, u32)| width <= largest.0 && height <= largest.1;
        if orientation == Orientation::NoTransforms && fits((width, height), LARGEST) {
            drop(decoder);
            let resolution = if fits((width, height), STAGE) { 1 } else { 2 };
            return Ok(Picture { data, extension, width, height, resolution, scale: 1.0 });
        }

        let profile = decoder.icc_profile().ok().flatten();
        // The new picture is in RGB, so a profile for anything else would not fit it.
        let profile = profile.filter(|p| p.get(16..20) == Some(b"RGB ") && p.len() <= MAX_PROFILE);
        let mut picture = DynamicImage::from_decoder(decoder)?;
        // Cameras save pictures sideways, and a note on how to turn them.
        picture.apply_orientation(orientation);
        let picture = picture.into_rgba8();
        let original = picture.width();
        let picture = shrink(picture);
        let (width, height) = picture.dimensions();

        let mut data = Vec::new();
        let mut encoder = PngEncoder::new(&mut data);
        if let Some(profile) = profile {
            // The colors are only a little off without it.
            let _ = encoder.set_icc_profile(profile);
        }
        encoder.write_image(picture.as_raw(), width, height, image::ExtendedColorType::Rgba8)?;
        let resolution = if fits((width, height), STAGE) { 1 } else { 2 };
        let scale = f64::from(width) / f64::from(original);
        Ok(Picture { data, extension: "png", width, height, resolution, scale })
    }
}

/// Makes a picture as large as fits in `LARGEST` if it is larger, without changing its shape.
fn shrink(picture: RgbaImage) -> RgbaImage {
    let (width, height) = picture.dimensions();
    if width <= LARGEST.0 && height <= LARGEST.1 {
        return picture;
    }
    let scale = (f64::from(LARGEST.0) / f64::from(width)).min(f64::from(LARGEST.1) / f64::from(height));
    let scaled = |size: u32| ((f64::from(size) * scale).round() as u32).max(1);
    let (new_width, new_height) = (scaled(width), scaled(height));
    // The pixels of the old picture that one of the new ones covers.
    let covered = |at: u32, new: u32, old: u32| {
        let edge = |at: u32| (u64::from(at) * u64::from(old) / u64::from(new)) as u32;
        edge(at)..edge(at + 1).max(edge(at) + 1)
    };
    RgbaImage::from_fn(new_width, new_height, |x, y| {
        // Clear pixels have a color too, which must not show at the edges.
        let (mut colors, mut alpha, mut count) = ([0; 3], 0, 0);
        for old_y in covered(y, new_height, height) {
            for old_x in covered(x, new_width, width) {
                let Rgba([red, green, blue, a]) = *picture.get_pixel(old_x, old_y);
                for (sum, color) in colors.iter_mut().zip([red, green, blue]) {
                    *sum += u64::from(color) * u64::from(a);
                }
                alpha += u64::from(a);
                count += 1;
            }
        }
        let average = |sum: u64, count: u64| ((sum + count / 2) / count.max(1)) as u8;
        let [red, green, blue] = colors.map(|sum| average(sum, alpha));
        Rgba([red, green, blue, average(alpha, count)])
    })
}

/// Finds the middle of an SVG, in the coordinates it uses for its shapes. Nothing if it does not say how large it is.
/// Scratch can work this out too, but gets it wrong if the coordinates do not start at 0.
///
/// Also returns what to put in the project. Scratch measures the shapes of an SVG without a `viewBox`, and while it loads
/// a project that can give 0, which makes the picture invisible. If the size is known, it gets a `viewBox`.
pub fn prepare_svg(mut data: Vec<u8>) -> (Vec<u8>, Option<(f64, f64)>) {
    let text = String::from_utf8_lossy(&data);
    let Some((start, attributes)) = svg_attributes(&text) else { return (data, None) };
    let find = |name| attributes.iter().find(|(other, _)| *other == name).map(|(_, value)| value.trim());
    let is_size = |size: &f64| size.is_finite() && *size > 0.0;
    if let Some(view) = find("viewBox") {
        let numbers =
            view.split(|c: char| c == ',' || c.is_ascii_whitespace()).filter(|part| !part.is_empty());
        let numbers: Vec<f64> = numbers.filter_map(|part| part.parse().ok()).collect();
        let center = match numbers[..] {
            [x, y, width, height]
                if x.is_finite() && y.is_finite() && is_size(&width) && is_size(&height) =>
            {
                Some((x + width / 2.0, y + height / 2.0))
            }
            _ => None,
        };
        return (data, center);
    }
    let size = |name| find(name).and_then(length).filter(is_size);
    let (Some(width), Some(height)) = (size("width"), size("height")) else { return (data, None) };
    // Text that is not UTF-8 has other positions than the file.
    if let Cow::Borrowed(_) = text {
        let view = format!(" viewBox=\"0 0 {width} {height}\"");
        data.splice(start..start, view.into_bytes());
    }
    (data, Some((width / 2.0, height / 2.0)))
}

/// A length in pixels. Percentages and lengths that depend on a font have none.
fn length(text: &str) -> Option<f64> {
    let unit = text.trim_start_matches(|c: char| !c.is_ascii_alphabetic() && c != '%');
    let pixels = match unit {
        "" | "px" => 1.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "in" => 96.0,
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        _ => return None,
    };
    let number: f64 = text[..text.len() - unit.len()].trim().parse().ok()?;
    Some(number * pixels)
}

/// The attributes of the `<svg>` tag that a file starts with, and the position where they begin.
fn svg_attributes(text: &str) -> Option<(usize, Vec<(&str, &str)>)> {
    let mut rest = text.trim_start_matches('\u{feff}').trim_start();
    while let Some(special) = rest.strip_prefix("<?").or_else(|| rest.strip_prefix("<!")) {
        let end = if rest.starts_with("<?") {
            "?>"
        } else if special.starts_with("--") {
            "-->"
        } else if special.find('[') < special.find('>') && special.contains('[') {
            // Some programs define names in square brackets here, with tags of their own.
            "]>"
        } else {
            ">"
        };
        rest = special.split_once(end)?.1.trim_start();
    }
    let rest = rest.strip_prefix('<')?;
    let (tag, mut rest) = rest.split_at(rest.find(|c: char| c.is_whitespace() || c == '>' || c == '/')?);
    if tag.rsplit(':').next() != Some("svg") {
        return None;
    }
    let start = text.len() - rest.len();
    let mut attributes = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.starts_with(['>', '/']) {
            return Some((start, attributes));
        }
        let (name, value) = rest.split_once('=')?;
        let value = value.trim_start();
        let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let (value, after) = value[1..].split_once(quote)?;
        attributes.push((name.trim_end(), value));
        rest = after;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_of_an_svg() {
        let center = |text: &str| prepare_svg(text.into()).1;
        assert_eq!(center("<svg viewBox=\"0 0 480 360\"></svg>"), Some((240.0, 180.0)));
        assert_eq!(center("<svg width='9' height='9' viewBox='-50,-50, 100 100'/>"), Some((0.0, 0.0)));
        assert_eq!(center("<svg width=\"100\" height=\"50px\">"), Some((50.0, 25.0)));
        assert_eq!(center("<svg width=\"1in\" height=\"72pt\">"), Some((48.0, 48.0)));
        let prolog = "\u{feff}<?xml version=\"1.0\"?>\n<!-- <svg viewBox=\"0 0 1 1\"> -->\n\
             <!DOCTYPE svg PUBLIC \"a\" \"b\" [ <!ENTITY ns \"c\"> ]>\n";
        let tag = "<svg:svg\n  data-viewBox = \"0 0 2 2\"\n  title=\"a > b\"\n  viewBox = \"10 20 30 40\" >";
        assert_eq!(center(&format!("{prolog}{tag}")), Some((25.0, 40.0)));
        assert_eq!(center(&format!("<!DOCTYPE svg PUBLIC \"a\" \"b\">{tag} [ ]>")), Some((25.0, 40.0)));
        for unknown in [
            "",
            "<svg/>",
            "<svg",
            "<svg width=\"100%\" height=\"100%\">",
            "<svg width=\"10\">",
            "<svg width=\"10\" height=\"10\" viewBox=\"0 0 ten 10\">",
            "<svg viewBox=\"0 0 0 10\">",
            "<svg viewBox=\"0 0 10\">",
            "<svg viewBox=0>",
            "<svg width=\"é\" height=é>",
            "<html viewBox=\"0 0 10 10\">",
            "<!-- <svg viewBox=\"0 0 10 10\">",
        ] {
            assert_eq!(center(unknown), None, "{unknown}");
        }
    }

    fn png(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        encoded(RgbaImage::from_fn(width, height, |x, y| Rgba(pixel(x, y))).into(), ImageFormat::Png)
    }

    fn encoded(picture: DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut data = Cursor::new(Vec::new());
        picture.write_to(&mut data, format).unwrap();
        data.into_inner()
    }

    fn pixels(picture: &Picture) -> RgbaImage {
        let pixels = image::load_from_memory(&picture.data).unwrap().into_rgba8();
        assert_eq!(pixels.dimensions(), (picture.width, picture.height));
        pixels
    }

    #[test]
    fn svgs_get_a_view_box() {
        let prepared = |data: &[u8]| prepare_svg(data.into()).0;
        let added = prepared("<?xml?><!-- é --><svg width=\"10\" height=\"2.5px\"><g/></svg>".as_bytes());
        let expected =
            "<?xml?><!-- é --><svg viewBox=\"0 0 10 2.5\" width=\"10\" height=\"2.5px\"><g/></svg>";
        assert_eq!(String::from_utf8(added).unwrap(), expected);
        for same in [
            &b"<svg viewBox=\"0 0 5 5\" width=\"10\" height=\"10\"/>"[..],
            b"<svg viewBox=\"\" width=\"10\" height=\"10\"/>",
            b"<svg width=\"10\"/>",
            b"<!-- \xe9 --><svg width=\"10\" height=\"10\"/>",
            b"not an svg",
        ] {
            assert_eq!(prepared(same), same);
        }
    }

    #[test]
    fn pictures_that_fit_are_not_changed() {
        for (width, height, resolution) in
            [(1, 1, 1), (480, 360, 1), (481, 10, 2), (10, 361, 2), (960, 720, 2)]
        {
            let data = png(width, height, |_, _| [1, 2, 3, 255]);
            let picture = Picture::read(data.clone()).unwrap();
            assert!(picture.data == data);
            assert_eq!((picture.width, picture.height, picture.resolution), (width, height, resolution));
            assert_eq!((picture.extension, picture.scale), ("png", 1.0));
        }
    }

    #[test]
    fn large_pictures_shrink_to_the_stage() {
        for (size, expected) in [
            ((1920, 1080), (960, 540)),
            ((1000, 2000), (360, 720)),
            ((961, 720), (960, 719)),
            ((5000, 1), (960, 1)),
        ] {
            let picture = Picture::read(png(size.0, size.1, |_, _| [9, 8, 7, 255])).unwrap();
            assert_eq!((picture.width, picture.height, picture.resolution), (expected.0, expected.1, 2));
            assert!(pixels(&picture).pixels().all(|pixel| *pixel == Rgba([9, 8, 7, 255])));
        }
        assert_eq!(Picture::read(png(1920, 1080, |_, _| [0; 4])).unwrap().scale, 0.5);
    }

    #[test]
    fn clear_pixels_do_not_color_the_edges() {
        let colors = |x, _| if x % 2 == 0 { [200, 100, 50, 255] } else { [0, 0, 0, 0] };
        let picture = Picture::read(png(1920, 2, colors)).unwrap();
        assert!(pixels(&picture).pixels().all(|pixel| *pixel == Rgba([200, 100, 50, 128])));
    }

    #[test]
    fn photos_are_turned_upright() {
        let photo =
            RgbaImage::from_fn(40, 20, |x, _| Rgba(if x < 20 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }));
        let jpg = encoded(DynamicImage::from(photo).into_rgb8().into(), ImageFormat::Jpeg);
        let plain = Picture::read(jpg.clone()).unwrap();
        assert!(plain.data == jpg);
        assert_eq!((plain.extension, plain.width, plain.height), ("jpg", 40, 20));

        // Exif data that only says to turn the picture 90 degrees clockwise.
        let exif =
            b"\xff\xe1\x00\x22Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        let turned = [&jpg[..2], exif, &jpg[2..]].concat();
        let picture = Picture::read(turned).unwrap();
        assert_eq!((picture.extension, picture.width, picture.height, picture.scale), ("png", 20, 40, 1.0));
        let pixels = pixels(&picture);
        assert!(pixels.get_pixel(10, 5).0[0] > 200 && pixels.get_pixel(10, 35).0[2] > 200);
    }

    #[test]
    fn other_files_are_refused() {
        let problem = |data: &[u8]| Picture::read(data.into()).err().unwrap();
        assert_eq!(problem(b"RIFF\0\0\0\0WEBPVP8 "), "is not a PNG or JPG picture");
        assert_eq!(problem(b""), "is not a PNG or JPG picture");
        assert!(problem(&png(5, 5, |_, _| [0; 4])[..20]).starts_with("cannot be read ("));
    }
}
