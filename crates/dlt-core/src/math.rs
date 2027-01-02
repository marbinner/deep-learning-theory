//! LaTeX to HTML at build time, through KaTeX. Pages ship finished markup and need no script.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::Write as _;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

use crate::tex;

/// Rendered formulas by (display mode, marks allowed, source).
type Cache = HashMap<(bool, bool, String), Result<String, String>>;

/// The formulas that have been typeset, for every thread of the program: the same source gives
/// the same markup wherever it is typeset, so a formula that one thread has typeset is not
/// typeset again by another.
static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(HashMap::new()));

// Whether formulas are typeset, judged or left as their source is said for a thread and not for
// the program, so that a command sets it for the vault it reads and for nothing else. A thread
// that takes over a part of that work takes the setting over with [`adopt`].
thread_local! {
    static UNTYPESET: Cell<bool> = const { Cell::new(false) };
    static VERDICTS: RefCell<Option<Arc<Mutex<Verdicts>>>> = const { RefCell::new(None) };
}

/// What a lock guards, also after a thread stopped while it held the lock: both the typeset
/// formulas and the verdicts are whole after every change.
fn locked<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The version of KaTeX that typesets the formulas. A file of verdicts carries it in its
/// name, so that another version judges every formula afresh.
const KATEX: &str = "0.4";

/// What earlier runs found out about formulas, by fingerprint: nothing wrong, or KaTeX's
/// message. Kept in a file, one line for a formula, to which a new verdict is added at once.
struct Verdicts {
    file: PathBuf,
    /// The file, open to be added to, from the first new verdict on: where the checkout is on
    /// another machine, opening and closing it for every formula takes longer than judging.
    open: Option<std::fs::File>,
    known: HashMap<u128, Option<String>>,
}

impl Verdicts {
    fn read(file: &Path) -> Verdicts {
        let mut known = HashMap::new();
        for line in std::fs::read_to_string(file).unwrap_or_default().lines() {
            let Some((print, verdict)) = line.split_once(' ') else { continue };
            let Ok(print) = u128::from_str_radix(print, 16) else { continue };
            match verdict.split_once(' ') {
                None if verdict == "ok" => known.insert(print, None),
                Some(("no", message)) => known.insert(print, Some(message.replace("\\n", "\n"))),
                _ => continue,
            };
        }
        Verdicts {
            file: file.to_path_buf(),
            open: None,
            known,
        }
    }

    /// Notes a verdict and adds it to the file. A file that cannot be written is no error:
    /// the next run then judges the formula again.
    fn keep(&mut self, print: u128, verdict: Option<String>) {
        // Two threads may have judged the same formula at the same time: it is written once.
        if self.known.contains_key(&print) {
            return;
        }
        let line = match &verdict {
            None => format!("{print:032x} ok\n"),
            Some(message) => format!("{print:032x} no {}\n", message.replace('\n', "\\n")),
        };
        if self.open.is_none() {
            if let Some(folder) = self.file.parent() {
                let _ = std::fs::create_dir_all(folder);
            }
            self.open = std::fs::OpenOptions::new().create(true).append(true).open(&self.file).ok();
        }
        if let Some(file) = &mut self.open {
            let _ = file.write_all(line.as_bytes());
        }
        self.known.insert(print, verdict);
    }
}

/// A formula's fingerprint: two runs of the FNV-1a hash over how it is typeset and its source.
fn fingerprint(tex: &str, display: bool, marks: bool) -> u128 {
    let mut prints = [0xcbf2_9ce4_8422_2325_u64, 0x8422_2325_cbf2_9ce4_u64];
    for byte in [display as u8, marks as u8].into_iter().chain(tex.bytes()) {
        for print in &mut prints {
            *print = (*print ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        prints[1] = prints[1].rotate_left(5);
    }
    (u128::from(prints[0]) << 64) | u128::from(prints[1])
}

/// From now on a formula is judged and not typeset: it is shown as its source, as with
/// [`leave_untypeset`], but what is wrong with it is still found. The verdict on each formula
/// is kept in a file of the folder, so that a formula is given to KaTeX once and not in every
/// run: typesetting takes most of the time of reading the vault, and a command that shows no
/// formula needs only to know that each can be typeset. A checkout without the file, such as
/// the one that the checks of a pull request run in, judges every formula.
pub fn judge_only(folder: &Path) {
    let file = folder.join(format!("formulas-katex-{KATEX}.txt"));
    VERDICTS.with(|v| *v.borrow_mut() = Some(Arc::new(Mutex::new(Verdicts::read(&file)))));
}

/// What a thread does with a formula: typesets it, judges it or leaves it as its source.
#[derive(Clone)]
pub struct Mode {
    untypeset: bool,
    verdicts: Option<Arc<Mutex<Verdicts>>>,
}

/// What this thread does with a formula, to hand to a thread that works beside it.
pub fn mode() -> Mode {
    Mode {
        untypeset: UNTYPESET.get(),
        verdicts: VERDICTS.with(|v| v.borrow().clone()),
    }
}

/// From now on this thread does with a formula what the thread that `mode` is from does, and
/// the two keep their verdicts together.
pub fn adopt(mode: &Mode) {
    UNTYPESET.set(mode.untypeset);
    VERDICTS.with(|v| v.borrow_mut().clone_from(&mode.verdicts));
}

fn judging() -> bool {
    VERDICTS.with(|v| v.borrow().is_some())
}

/// A formula as its source, for a command that shows none.
fn untypeset(tex: &str) -> String {
    let source = tex.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!("<code class=\"katex\">{source}</code>")
}

/// From now on formulas are shown as their source and are not typeset, which takes most of
/// the time of reading the vault. For a command that reads the notes for their names, their
/// links and their words and shows no formula: it then answers in a fraction of the time.
/// What is wrong with a formula is not found this way.
pub fn leave_untypeset() {
    UNTYPESET.set(true);
}

/// Commands that put links, styles or attributes into the page. Formulas do not need them,
/// and the marks this module adds must be the only ones.
const MARKUP: [&str; 8] = [
    "href",
    "url",
    "includegraphics",
    "htmlClass",
    "htmlId",
    "htmlStyle",
    "htmlData",
    "html",
];

/// Render one formula. The error is KaTeX's own message, which names the offending position.
pub fn render(tex: &str, display: bool) -> Result<String, String> {
    if let Some(name) = tex::commands(tex).into_iter().find(|name| MARKUP.contains(&name.as_str())) {
        return Err(format!("`\\{name}` is not allowed in a formula"));
    }
    compile(tex, display, false).map(|markup| lean(&markup))
}

fn compile(tex: &str, display: bool, marks: bool) -> Result<String, String> {
    if UNTYPESET.get() {
        return Ok(untypeset(tex));
    }
    if let Some(verdicts) = VERDICTS.with(|v| v.borrow().clone()) {
        let print = fingerprint(tex, display, marks);
        let known = locked(&verdicts).known.get(&print).cloned();
        // KaTeX is not asked while the verdicts are locked: the other threads go on meanwhile.
        let verdict = known.unwrap_or_else(|| {
            let verdict = typeset(tex, display, marks).err();
            locked(&verdicts).keep(print, verdict.clone());
            verdict
        });
        return match verdict {
            None => Ok(untypeset(tex)),
            Some(message) => Err(message),
        };
    }
    let key = (display, marks, tex.to_string());
    if let Some(hit) = locked(&CACHE).get(&key).cloned() {
        return hit;
    }
    // Nor while the typeset formulas are locked. Two threads may then typeset the same formula
    // at the same time, and both get the same markup.
    let result = typeset(tex, display, marks);
    locked(&CACHE).insert(key, result.clone());
    result
}

fn typeset(tex: &str, display: bool, marks: bool) -> Result<String, String> {
    katex::Opts::builder()
        .display_mode(display)
        // Only our own `\htmlData` marks need this; `render` has rejected the author's.
        .trust(marks)
        .build()
        .map_err(|e| e.to_string())
        .and_then(|opts| katex::render_with_opts(tex, &opts).map_err(|e| clean_error(&e.to_string())))
}

fn clean_error(raw: &str) -> String {
    const MARK: &str = "KaTeX parse error: ";
    match raw.find(MARK) {
        Some(at) => raw[at + MARK.len()..].trim_end_matches(['"', ')']).replace("\\\\", "\\"),
        None => raw.to_string(),
    }
}

/// A symbol to mark in the rendered formula, so that the page can say what it stands for.
#[derive(Clone, Debug)]
pub struct Mark {
    /// The symbol with its subscripts and superscripts, as a range of the formula's source.
    pub extent: Range<usize>,
    /// What the mark refers to, in letters and digits; it becomes the `data-sym` attribute.
    pub id: String,
    /// The symbol is a script written without braces (`x_i`) and needs braces to be marked.
    pub braced: bool,
    /// The symbol may be the argument of a command (`\frac a b`), where a mark cannot stand.
    pub risky: bool,
}

/// Render a formula with its symbols marked: each one is wrapped in a `span` with a
/// `data-sym` attribute.
///
/// A mark must not change how the formula looks. So the marked rendering is compared with an
/// unmarked one, and used only if the two are the same once the marks are taken out. If they
/// differ, or the marked source does not compile, fewer symbols are marked, and in the end none.
pub fn render_marked(tex: &str, display: bool, marks: &[Mark]) -> Result<String, String> {
    let plain = render(tex, display)?;
    // Where no formula is shown, which marks can stand does not matter.
    if UNTYPESET.get() || judging() {
        return Ok(plain);
    }
    let safe: Vec<Mark> = marks.iter().filter(|mark| !mark.risky).cloned().collect();
    for attempt in [marks, safe.as_slice()] {
        if attempt.is_empty() {
            continue;
        }
        // Braces around a bare script do not change the formula, but they do change the
        // markup, so the comparison is with the source that has the same braces.
        let Ok(reference) = compile(&weave(tex, attempt, false), display, false) else {
            continue;
        };
        if let Ok(marked) = compile(&weave(tex, attempt, true), display, true)
            && without_marks(visual(&marked)) == visual(&reference)
        {
            return Ok(lean(&with_source(&marked, tex)));
        }
    }
    Ok(plain)
}

/// The source with the marks, or only their braces, written in.
fn weave(tex: &str, marks: &[Mark], with_marks: bool) -> String {
    // (position, opening, order among equals, text). At one position, what closes comes
    // before what opens, inner marks close first and outer marks open first.
    let mut cuts: Vec<(usize, bool, isize, String)> = Vec::new();
    for mark in marks {
        let (open, close) = match (with_marks, mark.braced) {
            (true, true) => (format!("{{\\htmlData{{sym={}}}{{", mark.id), "}}"),
            (true, false) => (format!("\\htmlData{{sym={}}}{{", mark.id), "}"),
            (false, true) => ("{".to_string(), "}"),
            (false, false) => continue,
        };
        cuts.push((mark.extent.start, true, -(mark.extent.end as isize), open));
        cuts.push((mark.extent.end, false, -(mark.extent.start as isize), close.to_string()));
    }
    cuts.sort();
    let mut out = String::with_capacity(tex.len() + cuts.len() * 24);
    let mut at = 0;
    for (position, _, _, text) in cuts {
        out.push_str(&tex[at..position]);
        out.push_str(&text);
        at = position;
    }
    out.push_str(&tex[at..]);
    out
}

/// A formula as an emblem: only what is drawn, for a place where the words beside it say what
/// it stands for. A screen reader and a search engine then do not get the formula as text.
pub fn render_emblem(tex: &str) -> Result<String, String> {
    let markup = render(tex, false)?;
    Ok(format!("<span class=\"katex\">{}", visual(&markup)))
}

/// The part of KaTeX's output that is drawn, as opposed to the MathML for screen readers.
fn visual(markup: &str) -> &str {
    markup.find(VISUAL).map(|at| &markup[at..]).unwrap_or(markup)
}

/// How the element begins that holds what is drawn. It is the last one of a formula's markup.
const VISUAL: &str = "<span class=\"katex-html\"";

/// Classes that KaTeX puts on its `span` elements and that no rule of its stylesheet names, nor
/// one of the site's. They change nothing on the page and are left out.
pub const UNSTYLED: [&str; 10] = [
    "mord",
    "mtight",
    "enclosing",
    "mclose",
    "mopen",
    "mrel",
    "mbin",
    "mpunct",
    "mop",
    "minner",
];

/// The classes that KaTeX uses most, with the names that they have on the site. Formulas are the
/// largest part of a page, and most of a formula is the names of its classes. The stylesheet of
/// KaTeX gets the same names from [`lean_css`]. Any other class keeps its name.
pub const SHORT: [(&str, &str); 24] = [
    ("mathnormal", "a"),
    ("vlist-r", "b"),
    ("vlist", "c"),
    ("strut", "d"),
    ("base", "e"),
    ("mspace", "f"),
    ("pstrut", "g"),
    ("vlist-t", "h"),
    ("sizing", "i"),
    ("size3", "j"),
    ("reset-size6", "k"),
    ("msupsub", "l"),
    ("vlist-t2", "m"),
    ("vlist-s", "n"),
    ("nulldelimiter", "o"),
    ("size1", "p"),
    ("delimsizing", "q"),
    ("accent-body", "r"),
    ("mathcal", "s"),
    ("mathrm", "t"),
    ("mathbb", "u"),
    ("reset-size3", "v"),
    ("mfrac", "w"),
    ("frac-line", "x"),
];

/// The name that a class of KaTeX has on the site.
fn short(class: &str) -> &str {
    SHORT.iter().find(|(long, _)| *long == class).map_or(class, |(_, short)| short)
}

/// Complete inline styles repeated at least 5,000 times in the wiki's rendered notes.
/// Keep the list fixed across builds so a new note cannot renumber the styles on old
/// pages. The index is shared by the visual spans and their stylesheet. Other styles
/// stay inline, including any new values introduced by a different version of KaTeX.
const SHARED_STYLES: &[&str] = &[
    "height:2.7em",
    "margin-right:.2778em",
    "height:.15em",
    "height:3em",
    "margin-right:.1667em",
    "margin-right:.2222em",
    "height:1em;vertical-align:-.25em",
    "top:-2.55em;margin-left:0em;margin-right:.05em",
    "margin-right:.03588em",
    "top:-3.063em;margin-right:.05em",
    "margin-right:.02778em",
    "height:.6833em",
    "height:.4306em",
    "height:.3011em",
    "height:.6444em",
    "top:-3em",
    "margin-right:.13889em",
    "height:.6944em",
    "height:.3117em",
    "height:.1514em",
    "height:.625em;vertical-align:-.1944em",
    "height:.3361em",
    "margin-right:.10903em",
    "height:.8141em",
    "margin-right:.03148em",
    "height:.2861em",
    "margin-right:.07153em",
    "height:.8491em",
    "top:-3.113em;margin-right:.05em",
    "height:.8889em;vertical-align:-.1944em",
    "border-bottom-width:.04em",
    "top:-2.55em;margin-left:-.0359em;margin-right:.05em",
    "top:0em",
    "top:-3.23em",
    "margin-right:.05724em",
    "height:.2806em",
    "height:.8333em;vertical-align:-.15em",
    "margin-right:.10764em",
    "height:2.5em",
    "margin-right:.0037em",
    "height:.3283em",
    "height:.5806em;vertical-align:-.15em",
    "margin-right:.04398em",
    "margin-right:.01389em",
    "top:-2.55em;margin-left:-.0278em;margin-right:.05em",
    "height:.888em",
    "height:.6887em",
    "top:-3.677em",
    "margin-right:.05556em",
    "margin-right:.05278em",
    "top:-2.314em",
    "margin-right:.02691em",
    "height:3.05em",
    "height:.8444em;vertical-align:-.15em",
    "margin-right:.1132em",
    "margin-right:.07847em",
    "margin-right:.01968em",
    "margin-right:.03785em",
    "height:.6644em",
    "height:.8413em",
    "margin-right:.00773em",
    "top:-2.55em;margin-left:-.1389em;margin-right:.05em",
];

/// KaTeX's markup in fewer bytes: without the classes that no rule names, with short names for
/// the frequent ones, and with its lengths and attributes as short as HTML and CSS allow. Only
/// the part that is drawn is changed, and it looks the same with the stylesheet of [`lean_css`].
fn lean(markup: &str) -> String {
    let Some(start) = markup.find(VISUAL) else {
        return markup.to_string();
    };
    // The element itself keeps its name, by which `visual` finds it.
    let start = start + VISUAL.len();
    let mut out = String::with_capacity(markup.len());
    out.push_str(&markup[..start]);
    let mut rest = &markup[start..];
    while let Some(at) = rest.find("<span ") {
        let Some(end) = rest[at..].find('>').map(|end| at + end) else {
            break;
        };
        out.push_str(&rest[..at]);
        out.push_str("<span");
        // KaTeX writes every attribute as ` name="value"`, and no value has a quotation mark.
        let mut attributes = &rest[at + "<span".len()..end];
        while let Some((name, (value, after))) = attributes
            .split_once("=\"")
            .and_then(|(name, tail)| Some((name.trim(), tail.split_once('"')?)))
        {
            attributes = after;
            let value = match name {
                "class" => {
                    let kept = value.split_whitespace().filter(|class| !UNSTYLED.contains(class));
                    kept.map(short).collect::<Vec<_>>().join(" ")
                }
                "style" => {
                    let style = lean_style(value);
                    if let Some(i) = SHARED_STYLES.iter().position(|&known| known == style) {
                        out.push_str(&format!(" data-k={i}"));
                        continue;
                    }
                    style
                }
                _ => {
                    out.push_str(&format!(" {name}=\"{value}\""));
                    continue;
                }
            };
            if value.is_empty() {
                continue;
            }
            if value.contains(|c: char| c.is_whitespace() || "\"'=<>`&".contains(c)) {
                out.push_str(&format!(" {name}=\"{value}\""));
            } else {
                out.push_str(&format!(" {name}={value}"));
            }
        }
        out.push('>');
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Declarations of a style without what CSS does not need: the zero before a decimal point and
/// the semicolon at the end.
fn lean_style(style: &str) -> String {
    let style = style.trim_end_matches(';');
    let mut out = String::with_capacity(style.len());
    let mut chars = style.chars().peekable();
    while let Some(c) = chars.next() {
        let within = out.ends_with(|before: char| before.is_ascii_digit() || before == '.');
        if c == '0' && !within && chars.peek() == Some(&'.') {
            continue;
        }
        out.push(c);
    }
    out
}

/// KaTeX's stylesheet with the names that its classes have on the site.
pub fn lean_css(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(at) = rest.find('.') {
        out.push_str(&rest[..=at]);
        rest = &rest[at + 1..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(rest.len());
        out.push_str(short(&rest[..end]));
        rest = &rest[end..];
    }
    out.push_str(rest);
    // Keep the attributes local to the visual half of KaTeX. These rules follow its
    // defaults so that a shared dimension wins just as the inline dimension did.
    for (i, style) in SHARED_STYLES.iter().enumerate() {
        out.push_str(&format!(r#".katex .katex-html span[data-k="{i}"]{{{style}}}"#));
    }
    out
}

/// The markup without the `span` elements that carry a mark.
fn without_marks(markup: &str) -> String {
    let mut out = String::with_capacity(markup.len());
    // For each open `span`, whether it is a mark.
    let mut open: Vec<bool> = Vec::new();
    let mut rest = markup;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find('>').map(|e| e + 1).unwrap_or(rest.len());
        let tag = &rest[..end];
        let keep = if tag.starts_with("<span") {
            let mark = tag.contains(" data-sym=\"");
            open.push(mark);
            !mark
        } else if tag == "</span>" {
            !open.pop().unwrap_or(false)
        } else {
            true
        };
        if keep {
            out.push_str(tag);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Put the formula as its author wrote it back into the MathML annotation, which KaTeX fills
/// with the source it was given.
fn with_source(markup: &str, tex: &str) -> String {
    const OPEN: &str = "<annotation encoding=\"application/x-tex\">";
    let Some(start) = markup.find(OPEN).map(|at| at + OPEN.len()) else {
        return markup.to_string();
    };
    let Some(end) = markup[start..].find("</annotation>").map(|at| start + at) else {
        return markup.to_string();
    };
    let escaped = tex.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!("{}{}{}", &markup[..start], escaped, &markup[end..])
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_formula_is_written_in_few_bytes() {
        let raw = compile(r"\sqrt{x_1^2} + \frac{a}{b} \le 0.5", false, false).unwrap();
        let markup = lean(&raw);
        assert!(visual(&markup).len() < visual(&raw).len() * 4 / 5, "{markup}");
        // What a screen reader gets is as it was, and so is every character that is drawn.
        let words = |markup: &str| -> String {
            let mut inside = false;
            let keep = |c: &char| {
                inside = *c == '<' || inside && *c != '>';
                !inside && *c != '>'
            };
            markup.chars().filter(keep).collect()
        };
        assert_eq!(words(&markup), words(&raw));
        assert_eq!(markup.split(VISUAL).next(), raw.split(VISUAL).next());
        assert_eq!(markup.matches("</span>").count(), raw.matches("</span>").count());
        for class in UNSTYLED {
            assert!(!visual(&markup).contains(class), "{class}: {markup}");
        }
        assert_eq!(
            lean(
                "<span class=\"katex-html\" aria-hidden=\"true\"><span class=\"mord mtight\">2</span><span class=\"mord mathnormal\" data-sym=\"s1\" style=\"margin-right:0.05em;top:-10.05em;\">x</span></span>"
            ),
            "<span class=\"katex-html\" aria-hidden=\"true\"><span>2</span><span class=a data-sym=\"s1\" style=margin-right:.05em;top:-10.05em>x</span></span>"
        );
        assert_eq!(lean("<code class=\"katex\">a^2</code>"), "<code class=\"katex\">a^2</code>");
    }

    #[test]
    fn the_stylesheet_has_the_short_names() {
        let css = lean_css(".katex .vlist-t2{margin-right:-2px}.katex .vlist>span{top:0.5em}@font-face{src:url(fonts/a.woff2)}");
        assert!(css.starts_with(".katex .m{margin-right:-2px}.katex .c>span{top:0.5em}@font-face{src:url(fonts/a.woff2)}"));
    }

    #[test]
    fn shared_styles_round_trip_between_the_page_and_the_stylesheet() {
        let css = lean_css("");
        for (i, style) in SHARED_STYLES.iter().enumerate() {
            let raw = format!(r#"{VISUAL}><span class="strut" style="{style};"></span></span>"#);
            let markup = lean(&raw);
            assert_eq!(markup, format!("{VISUAL}><span class=d data-k={i}></span></span>"));
            assert!(css.contains(&format!(r#"span[data-k="{i}"]{{{style}}}"#)));
            assert!(markup.len() < raw.len());
        }
        // A familiar prefix is not a match for a style with extra declarations.
        let mixed = format!(r#"{VISUAL}><span style="height:2.7em;top:0.123em;"></span></span>"#);
        assert_eq!(lean(&mixed), format!("{VISUAL}><span style=height:2.7em;top:.123em></span></span>"));
    }

    use super::*;

    #[test]
    fn renders_and_reports_errors() {
        assert!(render(r"\frac{a}{b}", false).unwrap().contains("katex"));
        let err = render(r"\frac{a}{", true).unwrap_err();
        assert!(err.contains("Unexpected end of input"), "{err}");
        let err = render(r"\href{https://example.org}{x}", false).unwrap_err();
        assert!(err.contains("not allowed"), "{err}");
    }

    #[test]
    fn a_formula_is_judged_once_and_the_verdict_is_kept() {
        let folder = std::env::temp_dir().join(format!("dlt-verdicts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        judge_only(&folder);
        // A sound formula is shown as its source, and what is wrong with another is still said.
        assert_eq!(
            render(r"a < \frac{b}{c}", false).unwrap(),
            r#"<code class="katex">a &lt; \frac{b}{c}</code>"#
        );
        let err = render(r"\frac{a}{", true).unwrap_err();
        assert!(err.contains("Unexpected end of input"), "{err}");
        assert!(render(r"\href{https://example.org}{x}", false).is_err());
        // Which marks can stand is not asked where no formula is shown.
        assert_eq!(
            render_marked("n^2", false, &marks("n^2")).unwrap(),
            r#"<code class="katex">n^2</code>"#
        );
        // The file has a line for each formula that KaTeX was given, and the next run reads it.
        let file = folder.join(format!("formulas-katex-{KATEX}.txt"));
        let kept = std::fs::read_to_string(&file).unwrap();
        assert_eq!(kept.lines().count(), 3, "{kept}");
        assert_eq!(kept.lines().filter(|line| line.ends_with(" ok")).count(), 2, "{kept}");
        let read = Verdicts::read(&file);
        assert_eq!(read.known.get(&fingerprint(r"a < \frac{b}{c}", false, false)), Some(&None));
        assert_eq!(read.known.get(&fingerprint(r"\frac{a}{", true, false)), Some(&Some(err.clone())));
        // The same source typeset in another way is another formula.
        assert_ne!(fingerprint("a", false, false), fingerprint("a", true, false));
        assert_ne!(fingerprint("a", false, false), fingerprint("a", false, true));
        assert_ne!(fingerprint("ab", false, false), fingerprint("ba", false, false));
        // A verdict that is in the file is not asked for again: this one is wrong, and stands.
        std::fs::write(&file, format!("{:032x} ok\nnot a line\n", fingerprint(r"\frac{", false, false))).unwrap();
        judge_only(&folder);
        assert!(render(r"\frac{", false).is_ok());
        assert!(render(r"\frac{a}{", true).is_err());
        let _ = std::fs::remove_dir_all(&folder);
        // The name of the file changes with the version of KaTeX.
        assert!(include_str!("../../../Cargo.toml").contains(&format!("katex = \"{KATEX}\"")));
    }

    /// Marks for every symbol of a formula, numbered in order.
    fn marks(tex: &str) -> Vec<Mark> {
        // Every letter is a symbol; no subscript is part of a name.
        tex::atoms(tex, &|key| !key.contains("_{"))
            .into_iter()
            .enumerate()
            .map(|(id, atom)| Mark {
                extent: atom.extent,
                id: id.to_string(),
                braced: atom.bare_script,
                risky: atom.after_command,
            })
            .collect()
    }

    #[test]
    fn marks_are_woven_into_the_source() {
        let tex = r"\hat\beta_\lambda + x_{ij}";
        assert_eq!(
            weave(tex, &marks(tex), true),
            r"\htmlData{sym=0}{\hat\beta_{\htmlData{sym=1}{\lambda}}} + \htmlData{sym=2}{x_{\htmlData{sym=3}{i}\htmlData{sym=4}{j}}}"
        );
        assert_eq!(weave(tex, &marks(tex), false), r"\hat\beta_{\lambda} + x_{ij}");
    }

    #[test]
    fn marked_formulas_look_the_same() {
        for tex in [
            r"x_i",
            r"f'_i(x)",
            r"X^\top y",
            r"\hat\beta_\lambda = (X^\top X + \lambda I)^{-1} X^\top y",
            r"\operatorname{tr} A",
            r"\mathbb{E}_w \left[ \varphi(w^\top x) \right]",
            r"\sum_{i=1}^n x_i^2",
            r"R_X(\hat\beta; \beta) \to \begin{cases} \sigma^2 \dfrac{\gamma}{1-\gamma} & \text{for } \gamma < 1, \\[2ex] r^2 & \text{for } \gamma > 1. \end{cases}",
        ] {
            let marks = marks(tex);
            let marked = render_marked(tex, true, &marks).unwrap();
            assert_eq!(marked.matches("data-sym=").count(), marks.len(), "{tex}");
            assert!(!without_marks(visual(&marked)).contains("data-sym"), "{tex}");
            // The annotation holds the formula as written.
            assert!(
                marked.contains(&format!(
                    ">{}</annotation>",
                    tex.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
                )),
                "{tex}"
            );
            assert!(!marked.contains("htmlData"), "{tex}");
        }
    }

    #[test]
    fn a_mark_that_cannot_stand_is_left_out() {
        // `a` is the argument of `\frac`; without braces it cannot be wrapped.
        let tex = r"\frac a b + c";
        let marked = render_marked(tex, false, &marks(tex)).unwrap();
        assert!(!marked.contains("ParseError"));
        assert!(marked.contains("katex"));
    }
}
