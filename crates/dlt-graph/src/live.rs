//! The explorer that the page is showing, kept from one call to the next. The module of the
//! site (`dlt-web`) exports each function here to the page's script under the name `gx_` and
//! the function's name, with numbers for arguments: these are the calls of every frame, which
//! pass no text. What is not needed for every frame is asked in words, through [`respond`].
//!
//! The page reads the buffers in place, in the memory of the module: [`buffer`] gives the
//! address of each and [`length`] its length in words of four bytes.

use std::cell::RefCell;

use crate::data::Graph;
use crate::explore::{Explorer, Lens};

thread_local! {
    static LIVE: RefCell<Option<Explorer>> = const { RefCell::new(None) };
}

/// Runs `f` on the explorer, if there is one.
pub fn with<R>(f: impl FnOnce(&mut Explorer) -> R) -> Option<R> {
    LIVE.with_borrow_mut(|live| live.as_mut().map(f))
}

/// Takes over the graph from its two files.
pub fn load(bytes: &[u8], names: &str) -> Result<(), String> {
    let graph = Graph::read(bytes, names)?;
    LIVE.with_borrow_mut(|live| *live = Some(Explorer::new(graph)));
    Ok(())
}

/// The buffers, by number.
pub mod buffers {
    /// The places of the pages and the communities, two `f32` each, row after row of the
    /// texture.
    pub const PLACES: u32 = 0;
    /// The look of each dot to draw, with which page or community it is: those near the view.
    pub const NODES: u32 = 1;
    /// The two ends of each line to draw, as numbers of places. It changes with `LINKS`.
    pub const ENDS: u32 = 2;
    /// The look of each line to draw: those near the view, in the order of `ENDS`.
    pub const LINKS: u32 = 3;
    /// The names to draw.
    pub const LABELS: u32 = 4;
    /// The numbers of the view.
    pub const VIEW: u32 = 5;
    /// The box of the page under the pointer.
    pub const HOVER: u32 = 6;
    /// The first and the last place plus one that changed.
    pub const DIRTY: u32 = 7;
}

thread_local! {
    static DIRTY: RefCell<[u32; 2]> = const { RefCell::new([0; 2]) };
}

/// The address of a buffer in memory, or zero.
pub fn buffer(which: u32) -> usize {
    if which == buffers::DIRTY {
        let dirty = with(|e| e.dirty).unwrap_or((0, 0));
        return DIRTY.with_borrow_mut(|words| {
            *words = [dirty.0 as u32, dirty.1 as u32];
            words.as_ptr() as usize
        });
    }
    with(|e| match which {
        buffers::PLACES => e.out_places.as_ptr() as usize,
        buffers::NODES => e.out_nodes.as_ptr() as usize,
        buffers::ENDS => e.out_ends.as_ptr() as usize,
        buffers::LINKS => e.out_links.as_ptr() as usize,
        buffers::LABELS => e.out_labels.as_ptr() as usize,
        buffers::VIEW => e.out_view.as_ptr() as usize,
        buffers::HOVER => e.out_hover.as_ptr() as usize,
        _ => 0,
    })
    .unwrap_or(0)
}

/// The length of a buffer, in words of four bytes.
pub fn length(which: u32) -> usize {
    with(|e| match which {
        buffers::PLACES => e.out_places.len(),
        buffers::NODES => e.out_nodes.len(),
        buffers::ENDS => e.out_ends.len(),
        buffers::LINKS => e.out_links.len(),
        buffers::LABELS => e.out_labels.len(),
        buffers::VIEW => e.out_view.len(),
        buffers::HOVER => e.out_hover.len(),
        buffers::DIRTY => 2,
        _ => 0,
    })
    .unwrap_or(0)
}

/// Clears the marks of what changed, once the page has copied it.
pub fn copied() {
    with(|e| e.dirty = (usize::MAX, 0));
}

pub fn resize(width: f64, height: f64, ratio: f64) {
    with(|e| e.resize(width, height, ratio));
}

pub fn frame(now: f64) -> u32 {
    with(|e| e.frame(now)).unwrap_or(0)
}

/// What the pointer did: 0 went down, 1 moved, 2 went up, 3 was taken away, 4 left the
/// picture. The bits of `flags`: 1 for a finger, 2 for a key with which the browser opens a
/// link elsewhere. Returns what the page is to do (see [`crate::explore::act`]).
pub fn pointer(event: u32, id: u32, x: f64, y: f64, flags: u32) -> u32 {
    let touch = flags & 1 != 0;
    with(|e| match event {
        0 => {
            e.pointer_down(id, x, y, touch, flags & 2 != 0);
            0
        }
        1 => {
            e.pointer_move(id, x, y, touch);
            0
        }
        2 => e.pointer_up(id, false),
        3 => e.pointer_up(id, true),
        _ => {
            e.pointer_leave();
            0
        }
    })
    .unwrap_or(0)
}

pub fn wheel(x: f64, y: f64, delta: f64, pinch: u32) {
    with(|e| e.wheel(x, y, delta, pinch != 0));
}

pub fn key(key: u32, shift: u32) -> u32 {
    with(|e| e.key(key, shift != 0)).unwrap_or(0)
}

/// Selects a page by its number, or none for a negative number.
pub fn select(i: i32, bring: u32) {
    with(|e| e.select(usize::try_from(i).ok(), bring != 0));
}

/// Points at a page from a list beside the picture, or at none for a negative number.
pub fn point(i: i32) {
    with(|e| e.point_at(usize::try_from(i).ok()));
}

/// The page that a path from the selected page leads to, or none for a negative number.
pub fn target(i: i32) {
    with(|e| e.set_target(usize::try_from(i).ok()));
}

pub fn choose_target(on: u32) {
    with(|e| e.choose_target(on != 0));
}

/// The lens, by its place in [`Lens::ALL`].
pub fn lens(lens: u32) {
    with(|e| e.set_lens(Lens::ALL.get(lens as usize).copied().unwrap_or(Lens::Everything)));
}

pub fn depth(depth: u32) {
    with(|e| e.set_depth(depth as usize));
}

pub fn show_kind(kind: u32, on: u32) {
    with(|e| e.show_kind(kind as usize, on != 0));
}

pub fn show_group(group: u32, on: u32) {
    with(|e| e.show_group(group as usize, on != 0));
}

/// A colour of the palette, as red, green and blue in the three low bytes, red lowest.
pub fn colour(slot: u32, rgb: u32) {
    with(|e| e.set_colour(slot as usize, rgb));
}

pub fn fly_home() {
    with(|e| e.fly_home());
}

pub fn fly_to(i: u32) {
    with(|e| e.fly_to(i as usize));
}

/// The selected page, or -1.
pub fn selected() -> i32 {
    with(|e| e.selected().map_or(-1, |i| i as i32)).unwrap_or(-1)
}

/// The page under the pointer, or -1.
pub fn hover() -> i32 {
    with(|e| e.hover().map_or(-1, |i| i as i32)).unwrap_or(-1)
}

/// Whether the explorer waits for the page that a path is to lead to.
pub fn choosing() -> u32 {
    with(|e| u32::from(e.choosing_target())).unwrap_or(0)
}

/// Answers a request in words. The first line is the command:
///
/// - `links`: the pages linked with the selected one, a line for each relation: its name, a
///   tab, and the numbers of the pages.
/// - `path`: the path from the selected page to the target, a line for each step: the
///   relation that leads there, a tab, and the page; `none`, a tab and the target if there is
///   none.
/// - `state`: what the address keeps, as a query.
/// - `restore`, then a query: takes over what an address keeps.
/// - `find`, then what was typed, then the addresses that the search of the site found, one on
///   each line: the numbers of the pages found.
/// - `palette`: for each colour, its place and its name in the stylesheet.
pub fn respond(request: &str) -> Result<String, String> {
    let (command, rest) = request.split_once('\n').unwrap_or((request, ""));
    with(|e| match command.trim() {
        "links" => Ok(e.links_text()),
        "path" => Ok(e.path_text()),
        "state" => Ok(e.state()),
        "restore" => {
            e.restore(rest.trim());
            Ok(String::new())
        }
        "find" => {
            let mut lines = rest.lines();
            let query = lines.next().unwrap_or("");
            let addresses: Vec<String> = lines.map(str::to_string).collect();
            let found = e.find(query, &addresses, 8);
            Ok(found.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" "))
        }
        "palette" => Ok(e.palette_text()),
        other => Err(format!("unknown graph command `{other}`")),
    })
    .unwrap_or_else(|| Err("no graph has been loaded".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explore::tests_support::laid_out;

    #[test]
    fn the_page_loads_the_graph_and_reads_its_buffers() {
        assert_eq!(respond("links").unwrap_err(), "no graph has been loaded");
        assert_eq!(buffer(buffers::NODES), 0);
        let graph = laid_out(400, 1200);
        assert!(load(&graph.to_bytes()[..10], &graph.names()).is_err());
        load(&graph.to_bytes(), &graph.names()).unwrap();
        resize(900.0, 700.0, 2.0);
        let flags = frame(0.0);
        assert!(flags & crate::explore::changed::PLACES != 0);
        assert!(length(buffers::NODES) >= 3 * 400 && buffer(buffers::NODES) != 0);
        assert_eq!(length(buffers::VIEW), 16);
        assert_eq!(length(buffers::DIRTY), 2);
        let dirty = buffer(buffers::DIRTY) as *const u32;
        assert_eq!(unsafe { *dirty.add(1) } as usize, 400 + with(|e| e.communities()).unwrap());
        copied();
        assert_eq!(with(|e| e.dirty), Some((usize::MAX, 0)));
        // A click in the middle of nothing selects nothing; a page selected by number is.
        select(5, 0);
        assert_eq!(selected(), 5);
        assert!(!respond("links").unwrap().is_empty());
        lens(1);
        depth(2);
        assert!(respond("state").unwrap().contains("lens=rests-on&depth=2"));
        assert!(respond("find\nTopic\n").unwrap().split(' ').count() >= 1);
        assert!(respond("palette").unwrap().contains("--bg"));
        assert!(respond("dance").unwrap_err().contains("unknown graph command"));
        assert_eq!(pointer(9, 1, 0.0, 0.0, 0), 0);
        assert_eq!(hover(), -1);
    }
}
