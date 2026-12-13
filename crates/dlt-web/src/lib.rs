//! The part of the tool that runs in the reader's browser: it redraws the figures, explores
//! the graph of pages and searches the wiki.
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
//!
//! The graph of all pages is explored many times a second, and text would cost too much
//! there. Its calls are the functions whose names start with `gx_`, which take and return
//! numbers (see `dlt_graph::live`): the page hands over what the reader does, and reads what
//! to draw from buffers in the module's memory, at the addresses that `gx_buffer` gives,
//! without copying it through text. Only what is not needed for every frame, such as the
//! names of the pages linked with the selected one, is asked through `dlt_call`.

use dlt_graph::live;

/// Answers one request. This is all that the module does in words; the functions below move
/// bytes.
pub fn respond(request: &str) -> String {
    let (command, rest) = request.split_once('\n').unwrap_or((request, ""));
    let result = match command.trim() {
        "figure" => dlt_figures::respond(rest),
        "define" => dlt_figures::formula::respond(rest),
        "graph" => graph(rest),
        "search" => dlt_search::respond(rest),
        other => Err(format!("unknown command `{other}`")),
    };
    match result {
        Ok(text) => format!("ok\n{text}"),
        Err(reason) => format!("error\n{reason}"),
    }
}

/// A request about the graph. To find a page, the graph is first told what the search of the
/// site finds, if its index has been handed over, so that the graph finds what the search does.
fn graph(request: &str) -> Result<String, String> {
    let (command, rest) = request.split_once('\n').unwrap_or((request, ""));
    if command.trim() != "find" {
        return dlt_graph::respond(request);
    }
    let query = rest.lines().next().unwrap_or("");
    let found = dlt_search::web::addresses(query, 12).unwrap_or_default();
    dlt_graph::respond(&format!("find\n{query}\n{}", found.join("\n")))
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

// ---- The graph of all pages ---------------------------------------------------------------------

/// Takes over the graph from its two files, which the page wrote into memory that `dlt_alloc`
/// reserved: the numbers and the names. Both are released. Returns 1 if the graph was taken
/// over, and 0 if the files do not make a graph.
///
/// # Safety
///
/// Each address must come from `dlt_alloc` with the length given beside it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gx_load(numbers: *mut u8, numbers_len: usize, names: *mut u8, names_len: usize) -> u32 {
    let numbers = unsafe { reclaim(numbers, numbers_len) };
    let names = unsafe { reclaim(names, names_len) };
    u32::from(live::load(&numbers, &String::from_utf8_lossy(&names)).is_ok())
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_buffer(which: u32) -> usize {
    live::buffer(which)
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_length(which: u32) -> usize {
    live::length(which)
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_copied() {
    live::copied();
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_resize(width: f64, height: f64, ratio: f64) {
    live::resize(width, height, ratio);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_frame(now: f64) -> u32 {
    live::frame(now)
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_pointer(event: u32, id: u32, x: f64, y: f64, flags: u32) -> u32 {
    live::pointer(event, id, x, y, flags)
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_wheel(x: f64, y: f64, delta: f64, pinch: u32) {
    live::wheel(x, y, delta, pinch);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_key(key: u32, shift: u32) -> u32 {
    live::key(key, shift)
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_select(node: i32, bring: u32) {
    live::select(node, bring);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_point(node: i32) {
    live::point(node);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_target(node: i32) {
    live::target(node);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_choose_target(on: u32) {
    live::choose_target(on);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_choosing() -> u32 {
    live::choosing()
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_lens(lens: u32) {
    live::lens(lens);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_depth(depth: u32) {
    live::depth(depth);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_show_kind(kind: u32, on: u32) {
    live::show_kind(kind, on);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_show_group(group: u32, on: u32) {
    live::show_group(group, on);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_colour(slot: u32, rgb: u32) {
    live::colour(slot, rgb);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_fly_home() {
    live::fly_home();
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_fly_to(node: u32) {
    live::fly_to(node);
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_selected() -> i32 {
    live::selected()
}

#[unsafe(no_mangle)]
pub extern "C" fn gx_hover() -> i32 {
    live::hover()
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

    /// What the page does with a file: reserve memory and copy the bytes in.
    fn handed(bytes: &[u8]) -> (*mut u8, usize) {
        let address = dlt_alloc(bytes.len());
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), address, bytes.len()) };
        (address, bytes.len())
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
    fn a_figure_written_as_formulas_is_defined_then_drawn() {
        let spec = "id: web-parabola\ntitle: A parabola\nabout: The curve one plus the slope times the square of x, for x from zero to two, drawn to test the page's way of defining a figure written as formulas in a note.\nx: *x* | 0 .. 2\ny: value | 0 .. 5\ncontrol: a | slope *a* | 0 .. 2 step 0.1 | 1\nseries: value | 1 + a * x^2\n";
        assert_eq!(call("figure\nweb-parabola"), "error\nthere is no figure `web-parabola`");
        assert_eq!(call(&format!("define\n{spec}")), "ok\nweb-parabola");
        let answer = call("figure\nweb-parabola\na=2\nwidth=480\npart=picture");
        assert!(
            answer.starts_with("ok\n<svg") && answer.contains("viewBox=\"0 0 480 "),
            "{}",
            &answer[..answer.len().min(80)]
        );
        // Defining it again replaces it; a block with a mistake is refused with its line.
        assert_eq!(call(&format!("define\n{spec}")), "ok\nweb-parabola");
        let wrong = call(&format!("define\n{}", spec.replace("1 + a * x^2", "1 + b")));
        assert!(wrong.starts_with("error\nline 7 of the block: `b` is not a name"), "{wrong}");
    }

    #[test]
    fn what_cannot_be_answered_is_refused_with_a_reason() {
        assert_eq!(call("dance"), "error\nunknown command `dance`");
        assert_eq!(call(""), "error\nunknown command ``");
        assert_eq!(call("figure\nnone"), "error\nthere is no figure `none`");
    }

    #[test]
    fn the_graph_is_loaded_explored_and_read_in_place() {
        assert_eq!(call("graph\nlinks"), "error\nno graph has been loaded");
        let mut graph = dlt_graph::synthetic::wiki_like(500, 1500, &dlt_graph::synthetic::tables());
        let may = vec![true; 500];
        dlt_graph::layout::finish(&mut graph, &may);
        let (bytes, names) = (graph.to_bytes(), graph.names());
        // Files that do not make a graph are refused.
        let (a, a_len) = handed(&bytes[..7]);
        let (b, b_len) = handed(names.as_bytes());
        assert_eq!(unsafe { gx_load(a, a_len, b, b_len) }, 0);
        let (a, a_len) = handed(&bytes);
        let (b, b_len) = handed(names.as_bytes());
        assert_eq!(unsafe { gx_load(a, a_len, b, b_len) }, 1);
        gx_resize(1000.0, 700.0, 1.0);
        let flags = gx_frame(0.0);
        assert!(flags & dlt_graph::explore::changed::PLACES != 0);
        // The places of the pages are in memory, where the page reads them.
        let places = gx_buffer(live::buffers::PLACES) as *const f32;
        assert!(gx_length(live::buffers::PLACES) >= 2 * 500);
        assert_eq!(unsafe { *places.add(2 * 3) }, graph.at[3].0);
        // The reader clicks in the middle of the picture, and the explorer answers.
        gx_pointer(0, 1, 500.0, 350.0, 0);
        gx_pointer(2, 1, 500.0, 350.0, 0);
        gx_select(7, 0);
        assert_eq!(gx_selected(), 7);
        assert!(call("graph\nlinks").starts_with("ok\n"));
        // Without the index of the search, a page is found by its name.
        let name = graph.labels[11].clone();
        let found = call(&format!("graph\nfind\n{name}"));
        assert!(found.starts_with("ok\n11"), "{found}");
    }
}
