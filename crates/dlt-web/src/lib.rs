//! The part of the tool that runs in the reader's browser: it redraws the figures, moves the
//! graph of pages and searches the wiki.
//!
//! It is built for `wasm32-unknown-unknown` without any binding generator. The page and the
//! module exchange text through three functions:
//!
//! - `dlt_alloc(len)` reserves `len` bytes and returns their address, for the page to write
//!   a request into.
//! - `dlt_call(address, len)` takes over those bytes, answers the request, and returns the
//!   address of the answer: four bytes with its length, least significant first, and then
//!   the text.
//! - `dlt_free(address, len)` releases what `dlt_call` returned, `len` being the length of
//!   the text plus the four bytes.
//!
//! A request is a command on the first line and its arguments on the following lines. An
//! answer is `ok` or `error` on the first line, and then the result or the reason.

/// Answers one request. This is all that the module does; the functions below move bytes.
pub fn respond(request: &str) -> String {
    let (command, rest) = request.split_once('\n').unwrap_or((request, ""));
    let result = match command.trim() {
        "figure" => dlt_figures::respond(rest),
        "graph" => dlt_graph::respond(rest),
        "search" => dlt_search::respond(rest),
        other => Err(format!("unknown command `{other}`")),
    };
    match result {
        Ok(text) => format!("ok\n{text}"),
        Err(reason) => format!("error\n{reason}"),
    }
}

fn leak(bytes: Vec<u8>) -> *mut u8 {
    Box::into_raw(bytes.into_boxed_slice()).cast()
}

/// # Safety
///
/// `address` and `len` must describe bytes that `dlt_alloc` or `dlt_call` handed out and that
/// have not been released since.
unsafe fn reclaim(address: *mut u8, len: usize) -> Box<[u8]> {
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(address, len)) }
}

#[unsafe(no_mangle)]
pub extern "C" fn dlt_alloc(len: usize) -> *mut u8 {
    leak(vec![0; len])
}

/// # Safety
///
/// `address` must come from `dlt_alloc(len)` with the same `len`, and is released by this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlt_call(address: *mut u8, len: usize) -> *mut u8 {
    let request = unsafe { reclaim(address, len) };
    let answer = respond(&String::from_utf8_lossy(&request));
    let mut bytes = Vec::with_capacity(answer.len() + 4);
    bytes.extend_from_slice(&(answer.len() as u32).to_le_bytes());
    bytes.extend_from_slice(answer.as_bytes());
    leak(bytes)
}

/// # Safety
///
/// `address` must come from `dlt_call`, and `len` must be the length of its text plus four.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dlt_free(address: *mut u8, len: usize) {
    drop(unsafe { reclaim(address, len) });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the page does: write the request, call, read the answer, release it.
    fn call(request: &str) -> String {
        let address = dlt_alloc(request.len());
        unsafe {
            std::ptr::copy_nonoverlapping(request.as_ptr(), address, request.len());
            let answer = dlt_call(address, request.len());
            let len = u32::from_le_bytes(*answer.cast::<[u8; 4]>()) as usize;
            let text = String::from_utf8(std::slice::from_raw_parts(answer.add(4), len).to_vec()).unwrap();
            dlt_free(answer, len + 4);
            text
        }
    }

    #[test]
    fn a_figure_is_drawn_through_the_three_functions() {
        let id = dlt_figures::all()[0].id;
        let answer = call(&format!("figure\n{id}\nwidth=480"));
        assert!(
            answer.starts_with("ok\n<ul class=\"fig-legend\">"),
            "{}",
            &answer[..answer.len().min(80)]
        );
        assert!(answer.contains("viewBox=\"0 0 480 "));
    }

    #[test]
    fn what_cannot_be_answered_is_refused_with_a_reason() {
        assert_eq!(call("dance"), "error\nunknown command `dance`");
        assert_eq!(call(""), "error\nunknown command ``");
        assert_eq!(call("figure\nnone"), "error\nthere is no figure `none`");
    }
}
