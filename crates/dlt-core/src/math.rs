//! LaTeX to HTML at build time, through KaTeX. Pages ship finished markup and need no script.

use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static CACHE: RefCell<HashMap<(bool, String), Result<String, String>>> = RefCell::new(HashMap::new());
}

/// Render one formula. The error is KaTeX's own message, which names the offending position.
pub fn render(tex: &str, display: bool) -> Result<String, String> {
    let key = (display, tex.to_string());
    if let Some(hit) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return hit;
    }
    let result = katex::Opts::builder()
        .display_mode(display)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_reports_errors() {
        assert!(render(r"\frac{a}{b}", false).unwrap().contains("katex"));
        let err = render(r"\frac{a}{", true).unwrap_err();
        assert!(err.contains("Unexpected end of input"), "{err}");
    }
}
