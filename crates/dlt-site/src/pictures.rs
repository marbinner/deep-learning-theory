//! Every figure as a file: a picture with its title, its legend and the name of the site.
//!
//! On its page a figure is drawn as SVG inside the HTML, in the colours of the stylesheet.
//! A search engine for pictures finds only pictures that are files, and a message or a post
//! that links to a page shows one only as PNG. So the site draws each figure once more, as it
//! is when its page opens, in a file of its own beside that page. Its size is the one that
//! previews of links are cut to.

use std::sync::{Arc, LazyLock};

use anyhow::{Context, Result};
use dlt_core::config::Config;
use dlt_figures::Figure;
use resvg::{tiny_skia, usvg};

use crate::page::{Ctx, Page};

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 630;

/// Where the picture of a figure is, from the root of the site.
pub fn path(figure: &Figure) -> String {
    format!("figures/{}.png", figure.id)
}

/// The picture that stands for a page, in previews of a link to it and for search engines: of
/// a figure's page the figure, and of a note the figure at its top. Any other page has the
/// card of the site.
pub fn of_page(ctx: &Ctx, page: &Page) -> Option<&'static Figure> {
    match page.note {
        Some(i) => of_note(ctx, i),
        None => dlt_figures::find(page.path?.strip_prefix("figures/")?.trim_end_matches('/')),
    }
}

/// The picture of a note.
pub fn of_note(ctx: &Ctx, i: usize) -> Option<&'static Figure> {
    dlt_figures::find(&ctx.an.pictures[i].as_ref()?.figure)
}

/// The words by which the picture of a figure is credited.
pub fn credit(cfg: &Config) -> String {
    match cfg.base_url.split("://").nth(1) {
        Some(host) => format!("{} ({}), CC BY 4.0", cfg.site_name(), host.trim_end_matches('/')),
        None => format!("{}, CC BY 4.0", cfg.site_name()),
    }
}

/// The picture of a figure as data, with what it may be used for and how to credit it. Search
/// engines show the licence of a picture beside it.
pub fn data(cfg: &Config, figure: &Figure) -> serde_json::Value {
    let base = &cfg.base_url;
    let maker = serde_json::json!({ "@type": "Organization", "name": cfg.site_name(), "url": base });
    serde_json::json!({
        "@type": "ImageObject",
        "contentUrl": format!("{base}{}", path(figure)),
        "url": format!("{base}{}", path(figure)),
        "name": figure.title_text(),
        "caption": figure.about_text(),
        "width": WIDTH,
        "height": HEIGHT,
        "encodingFormat": "image/png",
        "license": crate::page::LICENSE,
        "acquireLicensePage": format!("{base}figures/{}/", figure.id),
        "creditText": credit(cfg),
        "copyrightNotice": format!("Contributors of the {}", cfg.site_name()),
        "creator": maker,
    })
}

/// Noto Sans in the three styles that a picture uses, and Noto Sans Math for the signs that it
/// lacks: cut down to Latin, Greek and the signs of mathematics. The pictures are the same on
/// every machine, whatever fonts it has.
const FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/pictures/NotoSans-Regular.ttf"),
    include_bytes!("../assets/pictures/NotoSans-Italic.ttf"),
    include_bytes!("../assets/pictures/NotoSans-SemiBold.ttf"),
    include_bytes!("../assets/pictures/NotoSansMath-Regular.ttf"),
];

static OPTIONS: LazyLock<usvg::Options<'static>> = LazyLock::new(|| {
    let mut fonts = usvg::fontdb::Database::new();
    for font in FONTS {
        fonts.load_font_data(font.to_vec());
    }
    usvg::Options {
        font_family: "Noto Sans".to_string(),
        fontdb: Arc::new(fonts),
        ..usvg::Options::default()
    }
});

/// What the stylesheet of the site says about the marks of a figure, for a page in the light
/// scheme: the colours of `:root` there, written out, since a picture knows no variables.
const STYLE: &str = "\
text { font-family: 'Noto Sans'; fill: #54595d; font-size: 12px; }\
.var { font-style: italic; }\
.s0 { color: #868c94; } .s1 { color: #257de0; } .s2 { color: #f47230; } .s3 { color: #00b894; }\
.fig-label { fill: #202122; }\
.fig-halo { paint-order: stroke; stroke: #ffffff; stroke-width: 3px; stroke-linejoin: round; }\
.fig-grid line { stroke: #eaecf0; }\
.fig-axis { stroke: #c8ccd1; }\
.fig-rule { stroke: #54595d; }\
.fig-area { fill: currentColor; fill-opacity: 0.22; }\
.fig-gap { fill: none; stroke: #ffffff; stroke-width: 2px; }\
.fig-line { fill: none; stroke: currentColor; stroke-width: 2px; stroke-linejoin: round; stroke-linecap: round; }\
.fig-dots circle { fill: currentColor; stroke: #ffffff; stroke-width: 2px; }\
.fig-head { fill: currentColor; }\
.fig-box { fill: currentColor; fill-opacity: 0.12; stroke: currentColor; stroke-width: 1.5px; }\
.fig-diagram text { font-size: 14px; }\
.title { fill: #202122; font-weight: 600; }\
.name { fill: #202122; font-size: 20px; font-weight: 600; }\
.host, .mark { font-size: 20px; }";

/// The room at the sides of the picture, and how much larger than on its page a figure is
/// drawn: a preview is often shown at half of its size.
const SIDE: f64 = 48.0;
const SCALE: f64 = 1.6;
/// The same for a diagram, from the largest. A diagram places its labels in a plane that
/// shrinks with the picture, and they do not: it takes the first of these at which no two of
/// its labels are on top of each other.
const DIAGRAM_SCALES: [f64; 5] = [1.35, 1.15, 1.0, 0.85, 0.75];
/// The least height for which a figure is drawn (see `Frame` in `dlt-figures`).
const LOWEST: f64 = 240.0;

/// The farthest that a path may reach from the picture, in pixels. A curve that diverges goes
/// tens of thousands of pixels beyond it, and the program that draws the picture leaves out a
/// path with such a point altogether.
const REACH: f64 = 3000.0;

/// The width of a line of text in pixels, as it is drawn.
fn width(line: &str, class: &str, size: f64) -> f64 {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9000\" height=\"100\"><style>{STYLE}</style><text class=\"{class}\" y=\"60\" style=\"font-size:{size}px\">{line}</text></svg>"
    );
    usvg::Tree::from_str(&svg, &OPTIONS).map_or(0.0, |tree| f64::from(tree.root().abs_bounding_box().width()))
}

/// Text that has variables in `<i>`, as a line of a picture has them.
fn spans(text: &str) -> String {
    text.replace("<i>", "<tspan class=\"var\">").replace("</i>", "</tspan>")
}

/// Text cut into lines no wider than `room`. A variable of several words that two lines share
/// is closed at the end of the one and opened again on the other.
fn lines(text: &str, class: &str, size: f64, room: f64) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut open = false;
    for word in text.split_whitespace() {
        let longer = lines.last().map(|line| format!("{line} {word}"));
        let closed = |line: &str| match line.rfind("<i>") > line.rfind("</i>") {
            true => format!("{line}</i>"),
            false => line.to_string(),
        };
        match longer {
            Some(line) if width(&spans(&closed(&line)), class, size) <= room => {
                *lines.last_mut().expect("there is a line to add to") = line;
            }
            _ => {
                if let Some(last) = lines.last_mut() {
                    open = last.rfind("<i>") > last.rfind("</i>");
                    *last = closed(last);
                }
                lines.push(if open { format!("<i>{word}") } else { word.to_string() });
            }
        }
    }
    lines
}

/// The entries of a legend, each with its mark, its colour and its name. The drawing has it as
/// a list in HTML: `<li><span class="fig-key fig-key-line s1"></span>Name</li>`.
fn entries(legend: &str) -> Vec<(&str, &str, &str)> {
    legend
        .split("<li>")
        .skip(1)
        .filter_map(|item| {
            let (key, rest) = item.split_once("\"></span>")?;
            let (mark, slot) = key.rsplit_once("fig-key-")?.1.split_once(' ')?;
            Some((mark, slot, rest.split("</li>").next()?))
        })
        .collect()
}

/// The picture of a figure as SVG that needs no stylesheet.
pub fn svg(cfg: &Config, figure: &Figure) -> String {
    let (wide, high) = (f64::from(WIDTH), f64::from(HEIGHT));
    let room = wide - 2.0 * SIDE;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{wide}\" height=\"{high}\" viewBox=\"0 0 {wide} {high}\"><style>{STYLE}</style><rect width=\"{wide}\" height=\"{high}\" fill=\"#ffffff\"/>"
    );
    // The title, in the largest size in which it takes two lines at most.
    let title = figure.title_html();
    let (size, title) = [38.0, 34.0, 30.0, 26.0]
        .into_iter()
        .map(|size| (size, lines(&title, "title", size, room)))
        .find(|(_, lines)| lines.len() < 3)
        .unwrap_or_else(|| (24.0, lines(&title, "title", 24.0, room)));
    let mut y = 34.0;
    for line in &title {
        y += size * 1.25;
        out.push_str(&format!(
            "<text class=\"title\" x=\"{SIDE}\" y=\"{y:.1}\" style=\"font-size:{size}px\">{}</text>",
            spans(line)
        ));
    }
    let args = |height: f64, scale: f64| {
        let size = [("width", ((room + 16.0) / scale).to_string()), ("height", height.to_string())];
        let size = size.each_ref().map(|(name, value)| (*name, value.as_str()));
        figure.args(&size).expect("a figure can be drawn at any size")
    };
    // The legend, in as many rows as it takes.
    let drawing = figure.drawing(&args(LOWEST, SCALE));
    let mut x = SIDE;
    let names = entries(&drawing.legend);
    if !names.is_empty() {
        y += 40.0;
    }
    for (mark, slot, name) in names {
        let name = spans(name);
        let taken = 40.0 + width(&name, "", 19.0);
        if x > SIDE && x + taken > wide - SIDE {
            x = SIDE;
            y += 28.0;
        }
        let at = y - 6.5;
        out.push_str(&format!("<g class=\"{slot}\" fill=\"currentColor\">"));
        out.push_str(&match mark {
            "dot" => format!("<circle cx=\"{}\" cy=\"{at}\" r=\"6\"/>", x + 14.0),
            "area" => format!(
                "<rect x=\"{}\" y=\"{}\" width=\"20\" height=\"15\" fill-opacity=\"0.45\"/>",
                x + 4.0,
                at - 7.5
            ),
            _ => format!("<rect x=\"{x}\" y=\"{}\" width=\"28\" height=\"4\" rx=\"2\"/>", at - 2.0),
        });
        out.push_str(&format!(
            "</g><text x=\"{}\" y=\"{y:.1}\" style=\"font-size:19px\">{name}</text>",
            x + 36.0
        ));
        x += taken + 26.0;
    }
    // The figure in the room that is left above the name of the site. Where the title and the
    // legend leave little of it, the figure is drawn smaller.
    let top = y + 12.0;
    let left = high - 58.0 - top;
    let drawn = |scale: f64| figure.drawing(&args((left / scale).floor(), scale)).picture;
    let (scale, picture) = if figure.is_diagram() {
        DIAGRAM_SCALES
            .into_iter()
            .map(|scale| (scale, drawn(scale)))
            .min_by_key(|(_, picture)| clashes(picture))
            .expect("there is a scale to draw a diagram at")
    } else {
        let scale = SCALE.min(left / LOWEST);
        (scale, drawn(scale))
    };
    // What the script reads, and what is said to who cannot see the picture, are no part of it.
    let picture = near(&without(&without(&picture, "data-hover"), "aria-label"));
    out.push_str(&format!(
        "<g transform=\"translate({} {top:.1}) scale({scale:.4})\">{}</g>",
        SIDE - 8.0,
        // A number at the end of an axis reaches a little beyond the drawing.
        picture.replacen("<svg ", "<svg overflow=\"visible\" ", 1)
    ));
    let host = cfg.base_url.split("://").nth(1).unwrap_or_default().trim_end_matches('/');
    let base = high - 26.0;
    out.push_str(&format!(
        "<line x1=\"{SIDE}\" x2=\"{}\" y1=\"{}\" y2=\"{}\" stroke=\"#eaecf0\"/><text class=\"name\" x=\"{SIDE}\" y=\"{base}\">∇ {}</text><text class=\"host\" x=\"{}\" y=\"{base}\" text-anchor=\"end\">{}</text></svg>",
        wide - SIDE,
        high - 56.0,
        high - 56.0,
        dlt_core::render::esc(cfg.site_name()),
        wide - SIDE,
        dlt_core::render::esc(host),
    ));
    out
}

/// How many pairs of labels of a drawing are on top of each other.
fn clashes(picture: &str) -> usize {
    fn labels(group: &usvg::Group, found: &mut Vec<usvg::Rect>) {
        for node in group.children() {
            match node {
                usvg::Node::Group(group) => labels(group, found),
                usvg::Node::Text(text) => found.push(text.abs_bounding_box()),
                _ => {}
            }
        }
    }
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"2000\" height=\"1000\"><style>{STYLE}</style>{picture}</svg>");
    let mut found = Vec::new();
    if let Ok(tree) = usvg::Tree::from_str(&svg, &OPTIONS) {
        labels(tree.root(), &mut found);
    }
    // The box of a text is as high as its font, with room above and below the letters.
    let over = |a: &usvg::Rect, b: &usvg::Rect| {
        let wide = a.right().min(b.right()) - a.left().max(b.left());
        let high = a.bottom().min(b.bottom()) - a.top().max(b.top());
        wide > 1.0 && high > 0.3 * a.height().min(b.height())
    };
    (0..found.len())
        .map(|i| found[i + 1..].iter().filter(|other| over(&found[i], other)).count())
        .sum()
}

/// The drawing with every point of its paths within [`REACH`].
fn near(markup: &str) -> String {
    let mut parts = markup.split(" d=\"");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (path, rest) = part.split_once('"').unwrap_or((part, ""));
        out.push_str(" d=\"");
        let mut number = String::new();
        // A letter or a space ends a number, and so does the end of the path.
        for c in path.chars().chain(['"']) {
            if c.is_ascii_digit() || c == '-' || c == '.' {
                number.push(c);
                continue;
            }
            if !number.is_empty() {
                match number.parse::<f64>() {
                    Ok(value) if value.abs() > REACH => out.push_str(&(REACH * value.signum()).to_string()),
                    _ => out.push_str(&number),
                }
                number.clear();
            }
            out.push(c);
        }
        out.push_str(rest);
    }
    out
}

/// The markup without an attribute of its first element.
fn without(markup: &str, name: &str) -> String {
    let Some((before, rest)) = markup.split_once(&format!(" {name}=\"")) else {
        return markup.to_string();
    };
    let after = rest.split_once('"').map_or("", |(_, after)| after);
    format!("{before}{after}")
}

/// The picture of a figure as the bytes of a PNG file.
pub fn png(cfg: &Config, figure: &Figure) -> Result<Vec<u8>> {
    file(&svg(cfg, figure)).with_context(|| format!("cannot draw the picture of `{}`", figure.id))
}

/// A picture written as SVG as the bytes of a PNG file.
fn file(svg: &str) -> Result<Vec<u8>> {
    let tree = usvg::Tree::from_str(svg, &OPTIONS)?;
    let mut drawn = tiny_skia::Pixmap::new(WIDTH, HEIGHT).context("no room for a picture")?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut drawn.as_mut());
    // The picture covers its background, so that no pixel is transparent and none needs to say so.
    let colours: Vec<u8> = drawn
        .data()
        .chunks_exact(4)
        .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .collect();
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    encoder.set_adaptive_filter(png::AdaptiveFilterType::Adaptive);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&colours)?;
    writer.finish()?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> Config {
        let text = "title: Test\nhome_title: \"Test Wiki: a reference\"\nbase_url: https://example.org/\n";
        let folder = std::env::temp_dir().join(format!("dlt-pictures-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("site.yaml");
        std::fs::write(&file, text).unwrap();
        let cfg = Config::load(&file).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        cfg
    }

    /// How many pixels of a picture have this colour, give or take a little.
    fn pixels(file: &[u8], colour: [u8; 3]) -> usize {
        let mut reader = png::Decoder::new(file).read_info().unwrap();
        let mut data = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut data).unwrap();
        assert_eq!((info.width, info.height, info.color_type), (WIDTH, HEIGHT, png::ColorType::Rgb));
        let near = |pixel: &&[u8]| pixel.iter().zip(colour).all(|(&a, b)| a.abs_diff(b) < 6);
        data.chunks_exact(3).filter(near).count()
    }

    #[test]
    fn a_picture_has_every_mark_of_its_figure_and_the_name_of_the_site() {
        let cfg = site();
        for id in ["double-descent-least-squares", "gradient-descent-maximum-margin"] {
            let figure = dlt_figures::find(id).unwrap();
            let drawn = svg(&cfg, figure);
            assert!(drawn.contains("∇ Test Wiki<") && drawn.contains(">example.org<"), "{drawn}");
            assert!(!drawn.contains("data-hover") && !drawn.contains("aria-label"), "{drawn}");
        }
        // The curve, which diverges at the threshold, and not only the dots beside it; and the
        // two areas, each in its colour at 22% on white.
        let whole = svg(&cfg, dlt_figures::find("double-descent-least-squares").unwrap());
        let dots = whole.replace("class=\"fig-line s1\"", "class=\"fig-line s1\" display=\"none\"");
        let blue = |svg: &str| pixels(&file(svg).unwrap(), [0x25, 0x7d, 0xe0]);
        assert!(blue(&whole) > blue(&dots) + 1000, "{} and {}", blue(&whole), blue(&dots));
        let file = file(&whole).unwrap();
        assert!(pixels(&file, [253, 224, 209]) > 10_000, "{}", pixels(&file, [253, 224, 209]));
        assert!(pixels(&file, [199, 239, 231]) > 10_000, "{}", pixels(&file, [199, 239, 231]));
    }

    #[test]
    fn a_line_is_cut_where_it_has_no_more_room_and_keeps_its_variables() {
        let whole = "the risk of <i>two words</i> against the number of parameters";
        let cut = lines(whole, "", 20.0, 200.0);
        assert!(cut.len() > 2, "{cut:?}");
        for line in &cut {
            assert_eq!(line.matches("<i>").count(), line.matches("</i>").count(), "{cut:?}");
            assert!(width(&spans(line), "", 20.0) <= 200.0, "{cut:?}");
        }
        let words = |text: &str| text.replace("<i>", "").replace("</i>", "");
        assert_eq!(words(&cut.join(" ")), words(whole));
        assert_eq!(lines("short", "", 20.0, 200.0), ["short"]);
    }

    #[test]
    fn labels_on_top_of_each_other_are_counted() {
        let label = |x: u32, y: u32| format!("<text x=\"{x}\" y=\"{y}\">a label</text>");
        let drawing = |labels: &[String]| format!("<svg width=\"400\" height=\"300\">{}</svg>", labels.concat());
        assert_eq!(clashes(&drawing(&[label(20, 40), label(20, 60), label(120, 40)])), 0);
        assert_eq!(clashes(&drawing(&[label(20, 40), label(24, 44), label(120, 40)])), 1);
    }

    #[test]
    fn a_path_stays_within_reach() {
        assert_eq!(
            near("<path class=\"a\" d=\"M0 -41660.7L1.5 20\"/><g><path d=\"M9 5000Z\"/></g>"),
            "<path class=\"a\" d=\"M0 -3000L1.5 20\"/><g><path d=\"M9 3000Z\"/></g>"
        );
    }
}
