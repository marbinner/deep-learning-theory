//! The words of a source: the passage of a paper that a statement rests on, kept in the note
//! of the statement, in a fenced block named `quote`. A reader compares the two without
//! looking for the place, and `dlt verify` confirms that the paper has the words.
//!
//! Two renderings of one passage agree in their words and rarely in their formulas: one
//! writes a formula as LaTeX, another as the characters of a PDF. So a quote is compared by
//! its words outside formulas, and every one of them has to be the paper's: a quote in which
//! one word may differ can say the opposite.

use crate::math;
use crate::render::esc;

/// What the fenced block is called.
pub const FENCE: &str = "quote";
/// A quote of fewer words could be found in any paper.
pub const FEWEST: usize = 8;
/// A quote is the passage that states the thing, not the page around it.
pub const MOST: usize = 200;
/// Each part of a quote between two omissions has at least this many words: single words can
/// be found anywhere, and strung together they say anything.
pub const FEWEST_IN_PART: usize = 4;
/// Stands where a quote leaves words of the passage out.
const OMISSION: &str = "[...]";

/// The quote blocks in the body of a note: each with the line it opens on, counted from the
/// first line of the body as 0, and its text. A block inside another fenced block, or inside
/// a comment, is an example and not a quote.
pub fn blocks(body: &str) -> Vec<(usize, String)> {
    /// A fence that is open.
    struct Fence {
        mark: char,
        length: usize,
        line: usize,
        quote: bool,
        text: String,
    }
    let mut found = Vec::new();
    let mut open: Option<Fence> = None;
    let mut in_comment = false;
    for (k, line) in body.lines().enumerate() {
        let trimmed = line.trim_start();
        let mark = trimmed.chars().next().filter(|c| *c == '`' || *c == '~');
        let length = mark.map_or(0, |mark| trimmed.chars().take_while(|c| *c == mark).count());
        match &mut open {
            Some(fence) => {
                if mark == Some(fence.mark) && length >= fence.length && trimmed[length..].trim().is_empty() {
                    if fence.quote {
                        found.push((fence.line, fence.text.trim().to_string()));
                    }
                    open = None;
                } else {
                    fence.text.push_str(line);
                    fence.text.push('\n');
                }
            }
            None if in_comment => in_comment = !line.contains("-->"),
            None => {
                if let Some(mark) = mark.filter(|_| length >= 3) {
                    open = Some(Fence {
                        mark,
                        length,
                        line: k,
                        quote: trimmed[length..].trim() == FENCE,
                        text: String::new(),
                    });
                } else if let Some(at) = line.find("<!--") {
                    in_comment = !line[at..].contains("-->");
                }
            }
        }
    }
    found
}

/// The words of a text outside its formulas, in lower case and without its single letters,
/// which are mostly the names of variables; and whether every formula that opens also closes.
fn read(text: &str) -> (Vec<String>, bool) {
    // Outside a formula, inside one opened by one dollar sign, or inside one opened by two.
    #[derive(PartialEq)]
    enum In {
        Text,
        Inline,
        Display,
    }
    let mut found = Vec::new();
    let mut word = String::new();
    let mut state = In::Text;
    let mut chars = text.chars().peekable();
    let mut close = |word: &mut String| {
        if word.chars().count() >= 2 {
            found.push(std::mem::take(word));
        }
        word.clear();
    };
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'$') {
            // A dollar sign that is one, not the mark of a formula.
            chars.next();
            close(&mut word);
        } else if c == '$' {
            close(&mut word);
            state = match state {
                In::Text if chars.peek() == Some(&'$') => {
                    chars.next();
                    In::Display
                }
                In::Text => In::Inline,
                // One dollar sign closes a formula that one opened. Of two formulas side by
                // side, "$a$$b$", the second starts where the first ends; but two dollar signs
                // before a space or the end of the text close the formula, as in "$a$$ and".
                In::Inline => {
                    let mut ahead = chars.clone();
                    if ahead.next() == Some('$') && ahead.peek().is_none_or(|c| c.is_whitespace()) {
                        chars.next();
                    }
                    In::Text
                }
                In::Display if chars.peek() == Some(&'$') => {
                    chars.next();
                    In::Text
                }
                In::Display => In::Display,
            };
        } else if state != In::Text {
        } else if c.is_alphanumeric() {
            word.extend(c.to_lowercase());
        } else {
            close(&mut word);
        }
    }
    close(&mut word);
    (found, state == In::Text)
}

/// The words of a text outside its formulas.
pub fn words(text: &str) -> Vec<String> {
    read(text).0
}

/// Whether every formula of the text that opens with a dollar sign also closes. In a quote
/// where one does not, words would pass for a formula and not be compared.
pub fn balanced(text: &str) -> bool {
    read(text).1
}

/// The parts of a quote between its omissions, each as its words.
pub fn parts(quote: &str) -> Vec<Vec<String>> {
    quote
        .replace("[…]", OMISSION)
        .split(OMISSION)
        .map(words)
        .filter(|part| !part.is_empty())
        .collect()
}

/// A part of a quote that the text does not have.
#[derive(Debug, PartialEq)]
pub struct Miss {
    /// Which part, counted from 1.
    pub part: usize,
    /// How many of its words would have to change to make it the nearest passage of the text.
    pub differ: usize,
    pub of: usize,
    /// The first words of that passage.
    pub nearest: String,
}

/// Whether `text` has the words `part` one after another; if not, where its nearest passage
/// ends and in how many words the two differ.
fn find(part: &[String], text: &[String]) -> Result<(), (usize, usize)> {
    // The cost of turning the part into a passage that ends at each word of the text: a word
    // added, left out or replaced costs one, and a passage may begin anywhere.
    let mut before: Vec<usize> = (0..=part.len()).collect();
    let mut best = (0, part.len());
    for (at, written) in text.iter().enumerate() {
        let mut now = Vec::with_capacity(part.len() + 1);
        now.push(0);
        for (k, word) in part.iter().enumerate() {
            let replace = before[k] + usize::from(word != written);
            now.push(replace.min(before[k + 1] + 1).min(now[k] + 1));
        }
        match now[part.len()] {
            0 => return Ok(()),
            cost if cost < best.1 => best = (at + 1, cost),
            _ => {}
        }
        before = now;
    }
    Err(best)
}

/// Whether `text` has every part of the quote, word for word. The parts may stand anywhere
/// in it: a quote may put the sentence that states a thing beside the one that says in what
/// setting.
pub fn locate(quote: &str, text: &str) -> Result<(), Miss> {
    let text = words(text);
    for (k, part) in parts(quote).iter().enumerate() {
        if let Err((end, differ)) = find(part, &text) {
            let start = end.saturating_sub(part.len());
            return Err(Miss {
                part: k + 1,
                differ,
                of: part.len(),
                nearest: text[start..end.min(start + 14)].join(" "),
            });
        }
    }
    Ok(())
}

/// The text of a paper from the page that arXiv renders of it, with every formula as the
/// LaTeX that the page gives for it, between dollar signs. A heading is on a line of its own
/// after a `#`.
pub fn text_of_page(html: &str) -> String {
    /// Elements whose content is not text of the paper.
    const SKIPPED: [&str; 9] = [
        "head",
        "script",
        "style",
        "nav",
        "svg",
        "button",
        "footer",
        "annotation",
        "annotation-xml",
    ];
    /// Elements that end a line.
    const BLOCKS: [&str; 20] = [
        "p",
        "div",
        "section",
        "article",
        "li",
        "ul",
        "ol",
        "tr",
        "table",
        "br",
        "figure",
        "figcaption",
        "blockquote",
        "dt",
        "dd",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
    ];
    // The paper is the article of the page; what is around it belongs to the site that shows it.
    let html = match (html.find("<article"), html.rfind("</article>")) {
        (Some(start), Some(end)) if start < end => &html[start..end],
        _ => html,
    };
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() / 3);
    let mut at = 0;
    while at < html.len() {
        // A line of the page ends where its markup says so, not where its source does.
        let Some(open) = html[at..].find('<').map(|found| at + found) else {
            decoded(&plain(&html[at..]), &mut out);
            break;
        };
        decoded(&plain(&html[at..open]), &mut out);
        if html[open..].starts_with("<!--") {
            at = html[open..].find("-->").map_or(html.len(), |end| open + end + 3);
            continue;
        }
        let Some(close) = html[open..].find('>').map(|found| open + found) else {
            break;
        };
        let tag = &html[open + 1..close];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>()
            .to_ascii_lowercase();
        at = close + 1;
        // Up to the end of the element with this name, which is taken to hold none like it.
        let skip_from = |from: usize| lower[from..].find(&format!("</{name}")).map_or(html.len(), |end| from + end);
        if closing {
            if BLOCKS.contains(&name.as_str()) || name == "h6" {
                out.push('\n');
            }
        } else if name == "math" {
            let formula = within(&attribute(tag, "alttext").unwrap_or_default());
            let display = attribute(tag, "display").is_some_and(|value| value == "block");
            let marks = if display { "$$" } else { "$" };
            out.push_str(marks);
            decoded(&formula, &mut out);
            out.push_str(marks);
            at = skip_from(at);
        } else if SKIPPED.contains(&name.as_str()) && !tag.ends_with('/') {
            at = skip_from(at);
        } else if let Some(level) = name.strip_prefix('h').and_then(|level| level.parse::<usize>().ok()) {
            out.push_str("\n\n");
            out.push_str(&"#".repeat(level.clamp(1, 6)));
            out.push(' ');
        } else if BLOCKS.contains(&name.as_str()) {
            out.push('\n');
        }
    }
    // One space between words, and at most one empty line between paragraphs.
    let mut tidy = String::with_capacity(out.len());
    let mut empty = 0;
    for line in out.lines() {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            empty += 1;
            continue;
        }
        if !tidy.is_empty() {
            tidy.push_str(if empty > 0 { "\n\n" } else { "\n" });
        }
        tidy.push_str(&line);
        empty = 0;
    }
    tidy.push('\n');
    tidy
}

/// A formula of a page as it stands between dollar signs. Where it has dollar signs of its
/// own, around mathematics inside its text, they become `\(` and `\)`: a dollar sign inside
/// the formula would close it.
fn within(formula: &str) -> String {
    if formula.matches('$').count() % 2 == 1 {
        return formula.replace('$', "");
    }
    let mut out = String::with_capacity(formula.len());
    let mut open = false;
    for c in formula.chars() {
        match c {
            '$' => {
                out.push_str(if open { "\\)" } else { "\\(" });
                open = !open;
            }
            c => out.push(c),
        }
    }
    out
}

/// Text between two tags as it goes into the text of the paper: on one line, and with a
/// dollar sign marked as one, since a bare one opens a formula.
fn plain(text: &str) -> String {
    text.replace(['\n', '\r'], " ").replace('$', "\\$")
}

/// The value of an attribute in the text of a tag.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    while let Some(found) = rest.find(name) {
        let before = rest[..found].chars().next_back();
        let after = rest[found + name.len()..].trim_start();
        if before.is_some_and(char::is_whitespace)
            && let Some(value) = after.strip_prefix('=')
        {
            let value = value.trim_start();
            let quote = value.chars().next()?;
            if quote == '"' || quote == '\'' {
                let inner = &value[1..];
                return Some(inner[..inner.find(quote)?].to_string());
            }
        }
        rest = &rest[found + name.len()..];
    }
    None
}

/// Text of a page with its character references resolved.
fn decoded(text: &str, out: &mut String) {
    let mut rest = text;
    while let Some(found) = rest.find('&') {
        out.push_str(&rest[..found]);
        rest = &rest[found..];
        let end = rest.find(';').filter(|end| *end <= 10);
        let character = end.and_then(|end| {
            let name = &rest[1..end];
            match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                _ => {
                    let number = name.strip_prefix('#')?;
                    let code = match number.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                        None => number.parse().ok()?,
                    };
                    char::from_u32(code)
                }
            }
        });
        match (character, end) {
            (Some(character), Some(end)) => {
                // A dollar sign written as a reference is one too, like those that `plain` marks.
                if character == '$' {
                    out.push('\\');
                }
                out.push(character);
                rest = &rest[end + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
}

/// A quote as a page shows it: its paragraphs, with each formula typeset if it can be and as
/// its source if not. The formulas are the paper's own and are not held to the wiki's notation.
pub fn shown(quote: &str) -> String {
    /// Where the next dollar sign is that marks a formula.
    fn mark(text: &str) -> Option<usize> {
        let mut from = 0;
        while let Some(found) = text[from..].find('$').map(|found| from + found) {
            if !text[..found].ends_with('\\') {
                return Some(found);
            }
            from = found + 1;
        }
        None
    }
    let words = |text: &str| esc(&text.replace("\\$", "$"));
    let mut out = String::new();
    for paragraph in quote.split("\n\n").filter(|paragraph| !paragraph.trim().is_empty()) {
        out.push_str("<p>");
        let mut rest = paragraph.trim();
        while let Some(found) = mark(rest) {
            out.push_str(&words(&rest[..found]));
            let display = rest[found..].starts_with("$$");
            let marks = if display { "$$" } else { "$" };
            let inner = &rest[found + marks.len()..];
            let Some(end) = inner.find(marks) else {
                rest = &rest[found..];
                break;
            };
            match math::render(inner[..end].trim(), display) {
                Ok(markup) => out.push_str(&markup),
                Err(_) => out.push_str(&format!("<code>{}</code>", esc(inner[..end].trim()))),
            }
            rest = &inner[end + marks.len()..];
        }
        out.push_str(&words(rest));
        out.push_str("</p>");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<html><head><title>A paper</title><style>p { x: y }</style></head><body>
<nav class="ltx_TOC"><ol><li>Contents that are no text</li></ol></nav>
<h2 class="ltx_title">1 Introduction</h2>
<div class="ltx_theorem"><h6 class="ltx_title">Theorem 1.</h6>
<p class="ltx_p">Let <math class="ltx_Math" alttext="X\in{\mathbb{R}}^{n\times p}" display="inline"><semantics><mi>X</mi><annotation encoding="application/x-tex">X</annotation></semantics></math>
have independent standard normal entries &amp; let the noise have variance <math alttext="\sigma^{2}"><mi>σ</mi></math>. Then the risk of the
minimum-norm interpolator is <math display="block" alttext="\sigma^{2}\frac{n}{p-n-1}"><mi>x</mi></math> whenever the model is over&#45;parameterized.</p></div>
<!-- a comment <p>with a tag</p> -->
<p>It follows that the risk falls again &#x2014; a second descent. Training cost $5 or &#36;6 for <math alttext="\text{each $k$}"><mi>k</mi></math> run.</p>
<script>var p = "<p>no text</p>";</script></body></html>"#;

    #[test]
    fn the_text_of_a_page_is_its_words_with_the_formulas_as_latex() {
        let text = text_of_page(PAGE);
        assert_eq!(
            text,
            "## 1 Introduction\n\n###### Theorem 1.\n\nLet $X\\in{\\mathbb{R}}^{n\\times p}$ have independent standard normal entries & let the noise have variance $\\sigma^{2}$. Then the risk of the minimum-norm interpolator is $$\\sigma^{2}\\frac{n}{p-n-1}$$ whenever the model is over-parameterized.\n\nIt follows that the risk falls again — a second descent. Training cost \\$5 or \\$6 for $\\text{each \\(k\\)}$ run.\n"
        );
    }

    #[test]
    fn two_formulas_side_by_side_do_not_swallow_the_text_after_them() {
        // An algorithm on an arXiv page can read "for $k=1$ to $N$$-1$ do".
        let text = "for $k=1$ to $N$$-1$ do the step. Then we see that the attack wins.";
        assert_eq!(
            words(text),
            [
                "for", "to", "do", "the", "step", "then", "we", "see", "that", "the", "attack", "wins"
            ]
        );
        assert!(balanced(text));
        assert!(locate("we see that the attack wins", text).is_ok());
        assert_eq!(words("an $$x + y$$ ox"), ["an", "ox"]);
        assert!(balanced("$$x$$ and $y$"));
        assert!(!balanced("an $open formula"));
        // A formula opened by one dollar sign and closed by two is closed.
        assert!(balanced("is $x_k = A x_{k-1}.$$"));
        assert_eq!(words("so $x$$ we go"), ["so", "we", "go"]);
    }

    #[test]
    fn a_quote_is_found_by_its_words_whatever_becomes_of_its_formulas() {
        let text = text_of_page(PAGE);
        // As the page has it.
        assert_eq!(
            locate(
                "Let $X\\in{\\mathbb{R}}^{n\\times p}$ have independent standard normal entries & let the noise have variance $\\sigma^{2}$. Then the risk of the minimum-norm interpolator is",
                &text
            ),
            Ok(())
        );
        // With the formulas written another way, another case, and another break of the lines.
        assert_eq!(
            locate(
                "let $X$ have independent standard normal\nentries & let the noise have variance $s^2$. Then the Risk of the minimum-norm interpolator is $$s^2 n/(p-n-1)$$ whenever the model is over-parameterized.",
                &text
            ),
            Ok(())
        );
        // With words left out where the quote says so.
        assert_eq!(
            locate(
                "have independent standard normal entries [...] Then the risk of the minimum-norm interpolator is [...] the risk falls again",
                &text
            ),
            Ok(())
        );
        // Not with one word that differs: it may be the word that matters.
        let miss = locate(
            "have independent standard normal entries & let the noise have variance $s^2$. Then the risk of the minimum-norm interpolator is not",
            &text,
        )
        .unwrap_err();
        assert_eq!((miss.part, miss.differ, miss.of), (1, 1, 20));
        // In any order, and not what the paper does not say.
        assert_eq!(
            locate(
                "the risk falls again [...] have independent standard normal entries & let the noise",
                &text
            ),
            Ok(())
        );
        let miss = locate(
            "the risk falls again [...] and the bias of the ridge estimator vanishes with the sample size",
            &text,
        )
        .unwrap_err();
        assert_eq!(miss.part, 2);
        let miss = locate(
            "Then the risk of the ridge estimator is always bounded by the bias of the model",
            &text,
        )
        .unwrap_err();
        assert_eq!((miss.part, miss.of), (1, 16));
        assert!(miss.differ >= 5, "{miss:?}");
        assert!(miss.nearest.contains("risk of the"), "{miss:?}");
    }

    #[test]
    fn the_quote_blocks_of_a_note_are_found() {
        let body = "The statement.\n\n```quote\nTheorem 1. Let $n$ be large.\n\nThen all is well.\n```\n\n## Proof\n\n```widget\nid: x\n```\n~~~quote\nAnother.\n~~~\n";
        assert_eq!(
            blocks(body),
            [
                (2, "Theorem 1. Let $n$ be large.\n\nThen all is well.".to_string()),
                (13, "Another.".to_string())
            ]
        );
        // An example of a block is not a block: in a longer fence, or in a comment of a template.
        assert!(blocks("````markdown\n```quote\nAn example.\n```\n````\n").is_empty());
        assert_eq!(
            blocks("<!-- Delete this:\n\n```quote\nAn example.\n```\n-->\n\n<!-- one line -->\n```quote\nThe words.\n```\n"),
            [(8, "The words.".to_string())]
        );
        assert_eq!(
            words("Theorem 1. Let $n$ be large; costs \\$5, $$x = y$$ done"),
            ["theorem", "let", "be", "large", "costs", "done"]
        );
        assert_eq!(parts("one two [...] three four […] five six").len(), 3);
        // A formula that never closes would hide the words after it from the comparison.
        assert!(balanced("costs \\$5 and $x$ and $$y$$"));
        assert!(!balanced("the risk is $R and never grows"));
    }

    #[test]
    fn a_quote_is_shown_with_its_formulas_typeset_where_they_can_be() {
        let html = shown("Let $x^2$ be <small>.\n\nThen $\\notacommand{x}$ holds.");
        assert_eq!(shown("It costs \\$5, or \\$6."), "<p>It costs $5, or $6.</p>");
        assert!(html.starts_with("<p>Let <span class=\"katex\">"), "{html}");
        assert!(
            html.contains(" be &lt;small&gt;.</p><p>Then <code>\\notacommand{x}</code> holds.</p>"),
            "{html}"
        );
    }
}
