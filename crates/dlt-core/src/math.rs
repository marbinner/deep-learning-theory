//! LaTeX to HTML at build time, through KaTeX. Pages ship finished markup and need no script.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;

use crate::tex;

/// Rendered formulas by (display mode, marks allowed, source).
type Cache = HashMap<(bool, bool, String), Result<String, String>>;

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(HashMap::new());
    static UNTYPESET: Cell<bool> = const { Cell::new(false) };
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
    compile(tex, display, false)
}

fn compile(tex: &str, display: bool, marks: bool) -> Result<String, String> {
    if UNTYPESET.get() {
        let source = tex.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        return Ok(format!("<code class=\"katex\">{source}</code>"));
    }
    let key = (display, marks, tex.to_string());
    if let Some(hit) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return hit;
    }
    let result = katex::Opts::builder()
        .display_mode(display)
        // Only our own `\htmlData` marks need this; `render` has rejected the author's.
        .trust(marks)
        .build()
        .map_err(|e| e.to_string())
        .and_then(|opts| katex::render_with_opts(tex, &opts).map_err(|e| clean_error(&e.to_string())));
    CACHE.with(|c| c.borrow_mut().insert(key, result.clone()));
    result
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
    /// What the mark refers to; it becomes the `data-sym` attribute.
    pub id: usize,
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
            return Ok(with_source(&marked, tex));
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
    markup.find("<span class=\"katex-html\"").map(|at| &markup[at..]).unwrap_or(markup)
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
            // In a script the class list is longer: `enclosing mtight`.
            let mark = tag.starts_with("<span class=\"enclosing") && tag.contains(" data-sym=\"");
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
    use super::*;

    #[test]
    fn renders_and_reports_errors() {
        assert!(render(r"\frac{a}{b}", false).unwrap().contains("katex"));
        let err = render(r"\frac{a}{", true).unwrap_err();
        assert!(err.contains("Unexpected end of input"), "{err}");
        let err = render(r"\href{https://example.org}{x}", false).unwrap_err();
        assert!(err.contains("not allowed"), "{err}");
    }

    /// Marks for every symbol of a formula, numbered in order.
    fn marks(tex: &str) -> Vec<Mark> {
        // Every letter is a symbol; no subscript is part of a name.
        tex::atoms(tex, &|key| !key.contains("_{"))
            .into_iter()
            .enumerate()
            .map(|(id, atom)| Mark {
                extent: atom.extent,
                id,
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
