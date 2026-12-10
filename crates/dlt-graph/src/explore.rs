//! The graph of all pages as the reader explores it. Everything that decides what is seen is
//! here: where the view is and how far it is zoomed, how much of each layer it shows, which
//! pages and links are shown, dimmed or left out, which names have room, what is under the
//! pointer, what is selected, dragged, found or walked to, and the shortest path between two
//! pages. The page's script hands over what the reader does and draws what this module wrote
//! into its buffers (see [`crate::live`]): it decides nothing.
//!
//! The buffers are made for WebGL. The places of the pages and of the communities are one
//! texture, which the links and the dots look up by number, so that moving the view changes no
//! buffer at all, only the numbers of the view, and dragging a page changes its place and those
//! of its neighbours and nothing else. The look of each dot and line is written again only when
//! what stands out changes.
//!
//! Distances are in the units of the layout ("world"), or in CSS pixels of the picture
//! ("screen"), whose origin is its top left corner.

use std::collections::{HashMap, VecDeque};

use crate::data::{Graph, OPEN};
use crate::force::{REST, Tree, push};

/// How many places a row of the texture of places holds.
pub const TEXTURE_WIDTH: usize = 1024;
/// The words of the look of a dot: colour, radius (of a page in pixels when it is shown in
/// full, of a community in units of the plane), width of its ring in pixels, and which node it
/// is (`n + k` for community `k`), whose place the texture holds.
pub const NODE_WORDS: usize = 4;
/// The words of the look of a line: colour, and width in pixels.
pub const LINK_WORDS: usize = 2;
/// The words of a name to draw: its place, the node it names, its style, and a number to
/// write after it (the pages of a community, or zero).
pub const LABEL_WORDS: usize = 5;

/// The colours, by their place in the palette that the page fills from its stylesheet.
pub const BACKGROUND: usize = 0;
pub const INK: usize = 1;
pub const MUTED: usize = 2;
pub const LINE: usize = 3;
pub const ACCENT: usize = 4;
/// The colour of each family of types, from this place on.
pub const COLOURS: usize = 8;
/// The colour of each group of relations, from this place on.
pub const GROUPS: usize = 24;
pub const PALETTE: usize = 48;

/// What a frame did, as bits of the number that [`Explorer::frame`] returns.
pub mod changed {
    /// Places changed: those of the nodes in [`super::Explorer::dirty`].
    pub const PLACES: u32 = 1;
    /// The look of the dots changed.
    pub const NODES: u32 = 2;
    /// The look of the lines changed.
    pub const LINKS: u32 = 4;
    /// What is selected, or the path, changed: the panel is to be made again.
    pub const PANEL: u32 = 8;
    /// Something moves: another frame is wanted.
    pub const MORE: u32 = 16;
    /// What the address keeps changed.
    pub const ADDRESS: u32 = 32;
}

/// The styles of a name, in the low byte of its style word; the next byte is its opacity.
pub mod style {
    pub const NORMAL: u32 = 0;
    pub const FAINT: u32 = 1;
    pub const STRONG: u32 = 2;
    pub const COMMUNITY: u32 = 3;
}

/// The keys that the explorer answers, as the page numbers them.
pub mod key {
    pub const LEFT: u32 = 1;
    pub const RIGHT: u32 = 2;
    pub const UP: u32 = 3;
    pub const DOWN: u32 = 4;
    pub const IN: u32 = 5;
    pub const OUT: u32 = 6;
    pub const ALL: u32 = 7;
    pub const ENTER: u32 = 8;
    pub const ESCAPE: u32 = 9;
}

/// What a press of the pointer or a key asks the page to do, beyond drawing.
pub mod act {
    pub const NOTHING: u32 = 0;
    pub const DONE: u32 = 1;
    /// Open the page that is selected.
    pub const OPEN: u32 = 2;
}

/// A preset view: what it shows stands out, and the rest is dimmed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lens {
    Everything,
    /// What the selected statement rests on: what it assumes and uses, and what those rest on.
    RestsOn,
    /// Where the selected assumption or definition is used, and where those are.
    UsedBy,
    /// The entries of the catalogue and what they are built from, coloured by family.
    Catalogue,
    /// The open problems and open conjectures, and what bears on them.
    Open,
}

impl Lens {
    pub const ALL: [Lens; 5] = [Lens::Everything, Lens::RestsOn, Lens::UsedBy, Lens::Catalogue, Lens::Open];

    pub fn key(self) -> &'static str {
        match self {
            Lens::Everything => "",
            Lens::RestsOn => "rests-on",
            Lens::UsedBy => "used-by",
            Lens::Catalogue => "catalogue",
            Lens::Open => "open",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lens::Everything => "Everything",
            Lens::RestsOn => "What it rests on",
            Lens::UsedBy => "Where it is used",
            Lens::Catalogue => "The catalogue",
            Lens::Open => "Open problems",
        }
    }
}

/// How a node or a line is shown.
const HIDDEN: u8 = 0;
const DIM: u8 = 1;
const SHOWN: u8 = 2;
const BRIGHT: u8 = 3;

/// The radius of a dot with this many links, in world units.
fn radius(links: usize) -> f32 {
    (4.0 + 1.6 * (links as f32).sqrt()).min(26.0)
}

/// How wide a name is in the type of the picture, 11 pixels high, guessed from its letters.
fn text_width(text: &str) -> f32 {
    text.chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | '.' | ',' | '\'' | '|' | '!' | ':' | ';' | 'I' => 2.6,
            'f' | 'r' | 't' | '-' | '(' | ')' | ' ' => 3.4,
            'm' | 'w' | 'M' | 'W' => 9.0,
            c if c.is_uppercase() => 7.3,
            _ => 6.0,
        })
        .sum()
}

/// A name cut to 30 letters, with a sign that something is missing, as the page writes it.
pub fn short(text: &str) -> String {
    if text.chars().count() <= 30 {
        return text.to_string();
    }
    let cut: String = text.chars().take(29).collect();
    format!("{}…", cut.trim_end())
}

fn smooth(low: f64, high: f64, value: f64) -> f64 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn rgba(colour: u32, alpha: f64) -> u32 {
    (colour & 0x00ff_ffff) | (((alpha.clamp(0.0, 1.0) * 255.0).round() as u32) << 24)
}

/// The view: the point of the plane in the middle of the picture, and how many pixels a unit
/// of the plane is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

/// A flight of the view from one camera to another.
struct Flight {
    from: Camera,
    to: Camera,
    /// When it began, in milliseconds; not a number until the first frame.
    start: f64,
}

const FLIGHT: f64 = 420.0;

/// What is under the pointer.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Under {
    Nothing,
    Node(usize),
    Community(usize),
}

/// A pointer that was pressed and has not been let go.
struct Press {
    id: u32,
    travel: f64,
    moved: bool,
    on: Under,
    /// With a key that makes the browser open the link in a new tab or window.
    modified: bool,
}

/// A node being dragged, and its neighbourhood, which follows it.
struct Drag {
    node: usize,
    /// The nodes that move: the dragged one and its neighbours a step or two out.
    members: Vec<usize>,
    /// For each node, its place among the members plus one, or zero.
    member: HashMap<usize, usize>,
    /// The links that touch a member, with the length they had when the drag began.
    springs: Vec<(usize, usize, f64)>,
    /// The push that the members felt from each other when the drag began. It is taken off,
    /// so that nothing moves until something is moved.
    rest: Vec<(f64, f64)>,
    velocity: Vec<(f64, f64)>,
    alpha: f64,
    held: bool,
}

/// How many nodes follow a dragged one at most.
const FOLLOWERS: usize = 300;

pub struct Explorer {
    pub graph: Graph,
    n: usize,
    m: usize,
    /// The places, in world units: the truth, of which the texture is a copy.
    at: Vec<(f64, f64)>,
    /// For each node, its links: `start[i]..start[i + 1]` in `around`.
    start: Vec<usize>,
    around: Vec<usize>,
    radius: Vec<f32>,
    width: Vec<f32>,
    /// The nodes from the most important down: the order in which they get names.
    order: Vec<usize>,
    /// For each type, the place of its colour in the palette.
    colour: Vec<usize>,
    /// The families of colour, in their order.
    pub colours: Vec<String>,
    /// For each relation, whether it is one of the lenses' chains.
    rests: Vec<bool>,
    catalogue: Vec<bool>,
    plain: Vec<bool>,
    tree: Tree,
    /// How far a page typically is from the nearest other page, in world units.
    spacing: f64,
    /// The communities: their middles, radii, sizes, and the links between them with how many
    /// links of pages each stands for.
    middle: Vec<(f64, f64)>,
    reach: Vec<f64>,
    size: Vec<usize>,
    bridges: Vec<(usize, usize, usize)>,
    /// For each link, the link between communities that it is part of, or `u32::MAX` if its
    /// pages are in one community.
    bridge_of: Vec<u32>,
    slug: HashMap<String, usize>,

    camera: Camera,
    screen: (f64, f64),
    ratio: f64,
    flight: Option<Flight>,

    hidden_kinds: Vec<bool>,
    hidden_groups: Vec<bool>,
    lens: Lens,
    depth: usize,
    hover: Option<usize>,
    selected: Option<usize>,
    target: Option<usize>,
    path: Vec<usize>,
    path_links: Vec<usize>,
    choosing_target: bool,

    pointers: Vec<(u32, f64, f64)>,
    press: Option<Press>,
    drag: Option<Drag>,

    node_state: Vec<u8>,
    link_state: Vec<u8>,
    restyle: bool,
    /// Pages whose ring alone is to be drawn again.
    rering: Vec<usize>,
    flags: u32,
    palette: [u32; PALETTE],
    /// The looks of every dot and line, in the order of the nodes and links, and the two ends
    /// of every line. The buffers that are drawn hold those near the view.
    node_looks: Vec<u32>,
    link_looks: Vec<u32>,
    all_ends: Vec<u32>,
    /// For each dot, where it is in the buffer of dots drawn, or `u32::MAX` if it is not there.
    slot: Vec<u32>,
    /// The part of the plane, and the zoom, for which what is drawn was last chosen; the
    /// pages and the links chosen; and whether the buffers drawn are to be written again.
    culled: Option<([f64; 4], f64)>,
    kept_nodes: Vec<u32>,
    kept_links: Vec<u32>,
    refill: bool,
    /// The box of the plane that each link spans, to choose quickly what is near the view,
    /// and whether a drag has moved pages since the boxes were measured.
    spans: Vec<[f32; 4]>,
    spans_stale: bool,

    pub out_places: Vec<f32>,
    pub out_nodes: Vec<u32>,
    pub out_ends: Vec<u32>,
    pub out_links: Vec<u32>,
    pub out_labels: Vec<u32>,
    pub out_view: [f32; 16],
    pub out_hover: [f32; 4],
    /// The first and the last node plus one whose places changed since the last frame.
    pub dirty: (usize, usize),
    /// The boxes of the names drawn in the last frame, for what is under the pointer.
    boxes: Vec<(usize, [f64; 4])>,
    grid: Vec<Vec<u32>>,
    grid_size: (usize, usize),
}

/// The cell of the grid by which names are kept apart, in pixels.
const CELL: f64 = 48.0;

impl Explorer {
    pub fn new(graph: Graph) -> Explorer {
        let n = graph.nodes();
        let m = graph.links();
        let c = graph.communities();
        let at: Vec<(f64, f64)> = graph.at.iter().map(|&(x, y)| (f64::from(x), f64::from(y))).collect();
        let mut start = vec![0usize; n + 1];
        for &(a, b) in &graph.ends {
            start[a as usize + 1] += 1;
            start[b as usize + 1] += 1;
        }
        for i in 0..n {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        let mut around = vec![0usize; 2 * m];
        for (k, &(a, b)) in graph.ends.iter().enumerate() {
            for end in [a as usize, b as usize] {
                around[fill[end]] = k;
                fill[end] += 1;
            }
        }
        let degree = |i: usize| start[i + 1] - start[i];
        let radius: Vec<f32> = (0..n).map(|i| radius(degree(i))).collect();
        let width: Vec<f32> = graph.labels.iter().map(|label| text_width(&short(label))).collect();
        // Hubs and articles before statements and papers of as many links; then by links.
        let colours: Vec<String> = graph.tables.kinds.iter().fold(Vec::new(), |mut list, kind| {
            if !list.contains(&kind.colour) {
                list.push(kind.colour.clone());
            }
            list
        });
        let colour: Vec<usize> = graph
            .tables
            .kinds
            .iter()
            .map(|kind| {
                COLOURS
                    + colours
                        .iter()
                        .position(|c| *c == kind.colour)
                        .unwrap_or(0)
                        .min(GROUPS - COLOURS - 1)
            })
            .collect();
        let weight = |i: usize| {
            let family = &graph.tables.kinds[graph.kind[i] as usize].colour;
            degree(i) as f64 * if family == "hub" || family == "article" { 2.0 } else { 1.0 }
        };
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| weight(b).total_cmp(&weight(a)).then(a.cmp(&b)));
        let keyed = |keys: &[&str]| {
            graph
                .tables
                .relations
                .iter()
                .map(|r| keys.contains(&r.key.as_str()))
                .collect::<Vec<bool>>()
        };
        let rests = keyed(&["assumes", "uses", "proof-uses"]);
        let catalogue = keyed(&["variant-of", "built-from"]);
        let plain = keyed(&["link"]);
        let tree = Tree::new(&at);
        let spacing = spacing(&at, &tree);
        let mut bridges: HashMap<(usize, usize), usize> = HashMap::new();
        for &(a, b) in &graph.ends {
            let (p, q) = (graph.community[a as usize] as usize, graph.community[b as usize] as usize);
            if p != q {
                *bridges.entry((p.min(q), p.max(q))).or_default() += 1;
            }
        }
        let mut bridges: Vec<(usize, usize, usize)> = bridges.into_iter().map(|((p, q), count)| (p, q, count)).collect();
        bridges.sort_unstable();
        let which: HashMap<(usize, usize), u32> = bridges.iter().enumerate().map(|(b, &(p, q, _))| ((p, q), b as u32)).collect();
        let bridge_of = graph
            .ends
            .iter()
            .map(|&(a, b)| {
                let (p, q) = (graph.community[a as usize] as usize, graph.community[b as usize] as usize);
                if p == q { u32::MAX } else { which[&(p.min(q), p.max(q))] }
            })
            .collect();
        let slug = graph.slugs.iter().enumerate().map(|(i, slug)| (slug.clone(), i)).collect();
        let kinds = graph.tables.kinds.len();
        let groups = graph.tables.groups.len();
        let mut explorer = Explorer {
            n,
            m,
            tree,
            at,
            start,
            around,
            radius,
            width,
            order,
            colour,
            colours,
            rests,
            catalogue,
            plain,
            spacing,
            middle: vec![(0.0, 0.0); c],
            reach: vec![0.0; c],
            size: vec![0; c],
            bridges,
            bridge_of,
            slug,
            camera: Camera { x: 0.0, y: 0.0, zoom: 1.0 },
            screen: (800.0, 600.0),
            ratio: 1.0,
            flight: None,
            hidden_kinds: vec![false; kinds],
            hidden_groups: vec![false; groups],
            lens: Lens::Everything,
            depth: 1,
            hover: None,
            selected: None,
            target: None,
            path: Vec::new(),
            path_links: Vec::new(),
            choosing_target: false,
            pointers: Vec::new(),
            press: None,
            drag: None,
            node_state: vec![SHOWN; n],
            link_state: vec![SHOWN; m],
            restyle: true,
            rering: Vec::new(),
            flags: changed::PLACES | changed::NODES | changed::LINKS,
            palette: default_palette(),
            node_looks: Vec::new(),
            link_looks: Vec::new(),
            all_ends: Vec::new(),
            slot: vec![u32::MAX; n + c],
            culled: None,
            kept_nodes: Vec::new(),
            kept_links: Vec::new(),
            refill: true,
            spans: Vec::new(),
            spans_stale: true,
            out_places: Vec::new(),
            out_nodes: Vec::new(),
            out_ends: Vec::new(),
            out_links: Vec::new(),
            out_labels: Vec::new(),
            out_view: [0.0; 16],
            out_hover: [0.0; 4],
            dirty: (0, n + c),
            boxes: Vec::new(),
            grid: Vec::new(),
            grid_size: (0, 0),
            graph,
        };
        explorer.measure_communities();
        explorer.write_places();
        explorer.all_ends = explorer
            .graph
            .ends
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .chain(explorer.bridges.iter().flat_map(|&(p, q, _)| [(n + p) as u32, (n + q) as u32]))
            .collect();
        explorer.fit();
        explorer
    }

    pub fn nodes(&self) -> usize {
        self.n
    }

    pub fn links(&self) -> usize {
        self.m
    }

    pub fn communities(&self) -> usize {
        self.middle.len()
    }

    pub fn camera(&self) -> Camera {
        self.camera
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn hover(&self) -> Option<usize> {
        self.hover
    }

    pub fn place(&self, i: usize) -> (f64, f64) {
        self.at[i]
    }

    pub fn lens(&self) -> Lens {
        self.lens
    }

    /// The middle, the reach and the number of pages of each community.
    fn measure_communities(&mut self) {
        let c = self.middle.len();
        let mut sum = vec![(0.0, 0.0); c];
        let mut count = vec![0usize; c];
        for i in 0..self.n {
            let k = self.graph.community[i] as usize;
            sum[k].0 += self.at[i].0;
            sum[k].1 += self.at[i].1;
            count[k] += 1;
        }
        let mut spread = vec![0.0; c];
        for k in 0..c {
            let share = count[k].max(1) as f64;
            self.middle[k] = (sum[k].0 / share, sum[k].1 / share);
        }
        for i in 0..self.n {
            let k = self.graph.community[i] as usize;
            let (dx, dy) = (self.at[i].0 - self.middle[k].0, self.at[i].1 - self.middle[k].1);
            spread[k] += dx * dx + dy * dy;
        }
        for k in 0..c {
            // The circle that holds most of its pages.
            self.reach[k] = (1.4 * (spread[k] / count[k].max(1) as f64).sqrt()).max(self.spacing * 0.6);
            self.size[k] = count[k];
        }
    }

    /// Copies the places into the texture: the pages, then the communities, row by row.
    fn write_places(&mut self) {
        let count = self.n + self.middle.len();
        let rows = count.div_ceil(TEXTURE_WIDTH).max(1);
        self.out_places.resize(2 * TEXTURE_WIDTH * rows, 0.0);
        for (i, &(x, y)) in self.at.iter().enumerate() {
            self.out_places[2 * i] = x as f32;
            self.out_places[2 * i + 1] = y as f32;
        }
        for (k, &(x, y)) in self.middle.iter().enumerate() {
            self.out_places[2 * (self.n + k)] = x as f32;
            self.out_places[2 * (self.n + k) + 1] = y as f32;
        }
        self.dirty = (0, count);
        self.flags |= changed::PLACES;
    }

    // ---- The view --------------------------------------------------------------------------

    /// The size of the picture in CSS pixels, and how many dots of the screen a pixel has.
    pub fn resize(&mut self, width: f64, height: f64, ratio: f64) {
        let first = self.screen == (800.0, 600.0) && self.flight.is_none() && self.selected.is_none();
        self.screen = (width.max(1.0), height.max(1.0));
        self.ratio = ratio.clamp(0.5, 4.0);
        if first {
            self.fit();
        }
    }

    /// The part of the plane that holds every page.
    fn bounds(&self) -> (f64, f64, f64, f64) {
        let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for &(x, y) in &self.at {
            (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
        }
        if self.at.is_empty() {
            return (-100.0, -100.0, 100.0, 100.0);
        }
        (left, top, right, bottom)
    }

    /// The camera that shows the rectangle with a margin.
    fn showing(&self, (left, top, right, bottom): (f64, f64, f64, f64)) -> Camera {
        let (w, h) = self.screen;
        let pad = 40.0;
        let zoom = ((w - 2.0 * pad).max(40.0) / (right - left).max(1.0)).min((h - 2.0 * pad).max(40.0) / (bottom - top).max(1.0));
        Camera {
            x: (left + right) / 2.0,
            y: (top + bottom) / 2.0,
            zoom: self.clamp_zoom(zoom),
        }
    }

    /// The closest view shows a few pages; the farthest the whole graph small in the middle.
    fn clamp_zoom(&self, zoom: f64) -> f64 {
        let (left, top, right, bottom) = self.bounds();
        let (w, h) = self.screen;
        let whole = ((w / (right - left).max(1.0)).min(h / (bottom - top).max(1.0))).max(1e-6);
        let closest = (w.min(h) / (12.0 * self.spacing)).max(whole);
        zoom.clamp(whole / 4.0, closest)
    }

    pub fn fit(&mut self) {
        self.camera = self.showing(self.bounds());
        self.flight = None;
    }

    fn fly(&mut self, to: Camera) {
        self.flight = Some(Flight {
            from: self.camera,
            to,
            start: f64::NAN,
        });
        self.flags |= changed::MORE;
    }

    pub fn fly_home(&mut self) {
        let to = self.showing(self.bounds());
        self.fly(to);
    }

    /// Flies to a node, near enough to see its pages and names.
    pub fn fly_to(&mut self, i: usize) {
        if i >= self.n {
            return;
        }
        let near = self.clamp_zoom(self.detail_zoom(0.9));
        let zoom = self.camera.zoom.max(near);
        let (x, y) = self.at[i];
        self.fly(Camera { x, y, zoom });
    }

    /// Flies to the pages of a community.
    fn fly_into(&mut self, k: usize) {
        let (x, y) = self.middle[k];
        let r = self.reach[k];
        let mut to = self.showing((x - r, y - r, x + r, y + r));
        to.zoom = to.zoom.max(self.clamp_zoom(self.detail_zoom(0.75)));
        self.fly(to);
    }

    /// The zoom at which the pages show this much of their detail.
    fn detail_zoom(&self, detail: f64) -> f64 {
        let (low, high) = DETAIL;
        (low + (high - low) * detail) / self.spacing
    }

    fn screen_of(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let c = self.camera;
        ((x - c.x) * c.zoom + self.screen.0 / 2.0, (y - c.y) * c.zoom + self.screen.1 / 2.0)
    }

    fn world_of(&self, (sx, sy): (f64, f64)) -> (f64, f64) {
        let c = self.camera;
        ((sx - self.screen.0 / 2.0) / c.zoom + c.x, (sy - self.screen.1 / 2.0) / c.zoom + c.y)
    }

    /// Moves the view by a distance on the screen.
    pub fn pan(&mut self, dx: f64, dy: f64) {
        self.flight = None;
        self.camera.x -= dx / self.camera.zoom;
        self.camera.y -= dy / self.camera.zoom;
    }

    /// Zooms by a factor, keeping the point under `(sx, sy)` where it is.
    pub fn zoom_by(&mut self, factor: f64, sx: f64, sy: f64) {
        self.flight = None;
        let before = self.world_of((sx, sy));
        self.camera.zoom = self.clamp_zoom(self.camera.zoom * factor);
        let after = self.world_of((sx, sy));
        self.camera.x += before.0 - after.0;
        self.camera.y += before.1 - after.1;
    }

    /// How much of the pages the view shows, from 0 (the communities alone) to 1 (the pages).
    pub fn detail(&self) -> f64 {
        if self.middle.len() < 2 {
            return 1.0;
        }
        smooth(DETAIL.0, DETAIL.1, self.camera.zoom * self.spacing)
    }

    /// How large a dot is drawn, as a share of its radius: dots shrink as the view moves out and
    /// the pages come closer together on the screen, down to a third of their size.
    fn dot(&self) -> f64 {
        (self.camera.zoom * self.spacing / DETAIL.1).clamp(0.3, 1.0)
    }

    fn screen_radius(&self, i: usize) -> f64 {
        (f64::from(self.radius[i]) * self.dot()).max(1.25)
    }

    // ---- What is under the pointer ------------------------------------------------------------

    /// The page at a point of the picture: the one whose dot is nearest, if the point is on
    /// it or close; otherwise the one whose name is there. Where the view shows the
    /// communities, a page counts only if its dot is large enough to be seen as one, and
    /// elsewhere the pointer is on its community.
    pub fn node_at(&self, sx: f64, sy: f64) -> Option<usize> {
        let (wx, wy) = self.world_of((sx, sy));
        let reach = (26.0 * self.dot() + 6.0) / self.camera.zoom;
        let far_out = self.detail() <= 0.15;
        let mut best: Option<(f64, usize)> = None;
        self.tree.within((wx - reach, wy - reach), (wx + reach, wy + reach), |i| {
            if self.node_state[i] == HIDDEN || (far_out && self.screen_radius(i) < 2.5) {
                return;
            }
            let (x, y) = self.screen_of(self.at[i]);
            let far = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
            let r = self.screen_radius(i) + 3.0;
            if far <= r && best.is_none_or(|(least, _)| far < least) {
                best = Some((far, i));
            }
        });
        if let Some((_, i)) = best {
            return Some(i);
        }
        self.boxes
            .iter()
            .find(|(i, b)| *i < self.n && sx >= b[0] && sx <= b[2] && sy >= b[1] && sy <= b[3])
            .map(|&(i, _)| i)
    }

    /// What is at a point: a page, or where the pages are not shown, a community.
    fn under(&self, sx: f64, sy: f64) -> Under {
        if let Some(i) = self.node_at(sx, sy) {
            return Under::Node(i);
        }
        if self.detail() < 0.6 {
            let (wx, wy) = self.world_of((sx, sy));
            let mut best: Option<(f64, usize)> = None;
            for (k, &(x, y)) in self.middle.iter().enumerate() {
                let far = ((x - wx).powi(2) + (y - wy).powi(2)).sqrt();
                if far <= self.reach[k] && best.is_none_or(|(least, _)| far / self.reach[k] < least) {
                    best = Some((far / self.reach[k], k));
                }
            }
            if let Some((_, k)) = best {
                return Under::Community(k);
            }
            if let Some(&(i, _)) = self
                .boxes
                .iter()
                .find(|(i, b)| *i >= self.n && sx >= b[0] && sx <= b[2] && sy >= b[1] && sy <= b[3])
            {
                return Under::Community(i - self.n);
            }
        }
        Under::Nothing
    }

    fn set_hover(&mut self, hover: Option<usize>) {
        if hover != self.hover {
            let before = self.hover;
            self.hover = hover;
            if self.selected.is_none() && self.path.is_empty() {
                // The page under the pointer and its neighbours stand out.
                self.restyle = true;
            } else {
                self.rering.extend(before);
                self.rering.extend(hover);
            }
        }
    }

    /// The width of the ring round a dot, in pixels: for the selected page, the page under the
    /// pointer and the target of a path.
    fn ring(&self, i: usize) -> f32 {
        if Some(i) == self.selected {
            2.5
        } else if Some(i) == self.hover || Some(i) == self.target {
            1.5
        } else {
            0.0
        }
    }

    /// Points at a page from outside the picture, as from a list of pages beside it, or at none.
    pub fn point_at(&mut self, i: Option<usize>) {
        if self.press.is_none() {
            self.set_hover(i.filter(|&i| i < self.n));
        }
    }

    // ---- The pointer and the keys ---------------------------------------------------------------

    /// A pointer went down. `touch` says it is a finger, `modified` that a key is held with
    /// which the browser opens a link elsewhere.
    pub fn pointer_down(&mut self, id: u32, sx: f64, sy: f64, touch: bool, modified: bool) {
        self.pointers.retain(|&(p, _, _)| p != id);
        self.pointers.push((id, sx, sy));
        if touch {
            self.set_hover(None);
        }
        if self.pointers.len() > 1 {
            // Two fingers zoom; neither drags any more.
            self.press = None;
            self.release();
            return;
        }
        self.flight = None;
        self.press = Some(Press {
            id,
            travel: 0.0,
            moved: false,
            on: self.under(sx, sy),
            modified,
        });
    }

    /// A pointer moved, pressed or not.
    pub fn pointer_move(&mut self, id: u32, sx: f64, sy: f64, touch: bool) {
        let Some(place) = self.pointers.iter().position(|&(p, _, _)| p == id) else {
            // A pointer over the picture with no button down: the page under it stands out.
            if !touch && self.press.is_none() {
                let hover = self.node_at(sx, sy);
                self.set_hover(hover);
            }
            return;
        };
        let (_, old_x, old_y) = self.pointers[place];
        if self.pointers.len() == 2 {
            let other = self.pointers[1 - place];
            let before = ((old_x - other.1).powi(2) + (old_y - other.2).powi(2)).sqrt();
            let after = ((sx - other.1).powi(2) + (sy - other.2).powi(2)).sqrt();
            self.pointers[place] = (id, sx, sy);
            let middle = ((sx + other.1) / 2.0, (sy + other.2) / 2.0);
            self.pan((sx - old_x) / 2.0, (sy - old_y) / 2.0);
            if before > 0.0 && after > 0.0 {
                self.zoom_by(after / before, middle.0, middle.1);
            }
            return;
        }
        self.pointers[place] = (id, sx, sy);
        let Some(press) = self.press.as_mut().filter(|press| press.id == id) else {
            return;
        };
        let (dx, dy) = (sx - old_x, sy - old_y);
        press.travel += (dx * dx + dy * dy).sqrt();
        if press.travel < 4.0 && !press.moved {
            return;
        }
        let first = !press.moved;
        press.moved = true;
        let on = press.on;
        if let (true, Under::Node(i)) = (first, on) {
            self.set_hover(None);
            self.begin_drag(i);
        }
        match (&mut self.drag, on) {
            (Some(_), Under::Node(_)) => {
                let (x, y) = self.world_of((sx, sy));
                self.hold(x, y);
            }
            _ => {
                self.pan(dx, dy);
            }
        }
    }

    /// A pointer went up. A press that did not move is a click: on a page it selects the page,
    /// or opens it if it was selected already; on a community it flies into it; on nothing it
    /// lets go of what was selected.
    pub fn pointer_up(&mut self, id: u32, cancel: bool) -> u32 {
        self.pointers.retain(|&(p, _, _)| p != id);
        let Some(press) = self.press.take_if(|press| press.id == id) else {
            return act::NOTHING;
        };
        if press.moved {
            self.release();
            return act::DONE;
        }
        if cancel || press.modified {
            return act::NOTHING;
        }
        match press.on {
            Under::Node(i) if self.choosing_target && Some(i) != self.selected => {
                self.set_target(Some(i));
                act::DONE
            }
            Under::Node(i) if Some(i) == self.selected => act::OPEN,
            Under::Node(i) => {
                self.select(Some(i), false);
                act::DONE
            }
            Under::Community(k) => {
                self.fly_into(k);
                act::DONE
            }
            Under::Nothing => {
                if self.choosing_target {
                    self.choose_target(false);
                } else {
                    self.select(None, false);
                }
                act::DONE
            }
        }
    }

    /// The pointer left the picture.
    pub fn pointer_leave(&mut self) {
        if self.press.is_none() {
            self.set_hover(None);
        }
    }

    /// A turn of the wheel, in pixels; a pinch on a trackpad turns finer.
    pub fn wheel(&mut self, sx: f64, sy: f64, delta: f64, pinch: bool) {
        let rate = if pinch { 0.01 } else { 0.0015 };
        self.zoom_by((-delta * rate).exp(), sx, sy);
    }

    /// A key. With a page selected, an arrow walks to the linked page that lies most nearly
    /// that way; without one, or with `shift`, the arrows move the view.
    pub fn key(&mut self, key: u32, shift: bool) -> u32 {
        let (w, h) = self.screen;
        let arrow = match key {
            key::LEFT => Some((-1.0, 0.0)),
            key::RIGHT => Some((1.0, 0.0)),
            key::UP => Some((0.0, -1.0)),
            key::DOWN => Some((0.0, 1.0)),
            _ => None,
        };
        if let Some((dx, dy)) = arrow {
            if let (false, Some(s)) = (shift, self.selected)
                && let Some(j) = self.walk(s, (dx, dy))
            {
                self.select(Some(j), true);
                return act::DONE;
            }
            self.pan(-dx * 90.0, -dy * 90.0);
            return act::DONE;
        }
        match key {
            key::IN => self.zoom_by(1.0 / 0.7, w / 2.0, h / 2.0),
            key::OUT => self.zoom_by(0.7, w / 2.0, h / 2.0),
            key::ALL => self.fly_home(),
            key::ENTER if self.selected.is_some() => return act::OPEN,
            key::ESCAPE if self.choosing_target => self.choose_target(false),
            key::ESCAPE if self.target.is_some() => self.set_target(None),
            key::ESCAPE if self.selected.is_some() => self.select(None, false),
            _ => return act::NOTHING,
        }
        act::DONE
    }

    /// The neighbour of `s` that lies most nearly in the direction given.
    fn walk(&self, s: usize, (dx, dy): (f64, f64)) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        for k in self.links_of(s) {
            if self.link_state[k] == HIDDEN {
                continue;
            }
            let j = self.other(k, s);
            let (vx, vy) = (self.at[j].0 - self.at[s].0, self.at[j].1 - self.at[s].1);
            let length = (vx * vx + vy * vy).sqrt().max(1e-9);
            let cos = (vx * dx + vy * dy) / length;
            if cos < 0.34 {
                continue;
            }
            // Straight ahead counts more than near.
            let score = (2.0 - cos) * (2.0 - cos) * length;
            if best.is_none_or(|(least, b)| score < least || (score == least && j < b)) {
                best = Some((score, j));
            }
        }
        best.map(|(_, j)| j)
    }

    // ---- What the reader chooses ----------------------------------------------------------------

    /// Selects a page, or none. With `bring`, the view flies to it if it is not in view.
    pub fn select(&mut self, i: Option<usize>, bring: bool) {
        let i = i.filter(|&i| i < self.n && self.node_state[i] != HIDDEN);
        if i != self.selected {
            self.selected = i;
            self.target = None;
            self.path.clear();
            self.path_links.clear();
            self.choosing_target = false;
            self.restyle = true;
            self.flags |= changed::PANEL | changed::ADDRESS;
        }
        if let (Some(i), true) = (i, bring)
            && (!self.in_view(i) || self.detail() < 0.5)
        {
            self.fly_to(i);
        }
    }

    fn in_view(&self, i: usize) -> bool {
        let (x, y) = self.screen_of(self.at[i]);
        let (w, h) = self.screen;
        x > 60.0 && x < w - 60.0 && y > 60.0 && y < h - 60.0
    }

    /// Starts or stops waiting for the page that a path from the selected one is to lead to.
    pub fn choose_target(&mut self, on: bool) {
        let on = on && self.selected.is_some();
        if on != self.choosing_target {
            self.choosing_target = on;
            self.flags |= changed::PANEL;
        }
    }

    pub fn choosing_target(&self) -> bool {
        self.choosing_target
    }

    /// The page that the path from the selected page leads to, or none.
    pub fn set_target(&mut self, j: Option<usize>) {
        self.choosing_target = false;
        self.target = j.filter(|&j| j < self.n && Some(j) != self.selected);
        self.find_path();
        self.restyle = true;
        self.flags |= changed::PANEL | changed::ADDRESS;
        if !self.path.is_empty() {
            let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for &i in &self.path {
                let (x, y) = self.at[i];
                (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
            }
            // The whole path, and no closer than needed to read its names.
            let pad = self.spacing;
            let mut to = self.showing((left - pad, top - pad, right + pad, bottom + pad));
            to.zoom = to.zoom.min(self.clamp_zoom(self.detail_zoom(1.0)).max(self.camera.zoom));
            self.fly(to);
        }
    }

    pub fn set_lens(&mut self, lens: Lens) {
        if lens != self.lens {
            self.lens = lens;
            self.restyle = true;
            self.flags |= changed::ADDRESS;
        }
    }

    /// How many steps from the selected page count as near it.
    pub fn set_depth(&mut self, depth: usize) {
        let depth = depth.clamp(1, 4);
        if depth != self.depth {
            self.depth = depth;
            self.restyle = true;
            self.flags |= changed::ADDRESS;
        }
    }

    pub fn show_kind(&mut self, kind: usize, on: bool) {
        if let Some(hidden) = self.hidden_kinds.get_mut(kind)
            && *hidden == on
        {
            *hidden = !on;
            self.filtered();
        }
    }

    pub fn show_group(&mut self, group: usize, on: bool) {
        if let Some(hidden) = self.hidden_groups.get_mut(group)
            && *hidden == on
        {
            *hidden = !on;
            self.filtered();
        }
    }

    /// What is left out changed: what was chosen and is now left out is let go of.
    fn filtered(&mut self) {
        self.restyle = true;
        self.flags |= changed::ADDRESS | changed::PANEL;
        self.style();
        if self.selected.is_some_and(|s| self.node_state[s] == HIDDEN) {
            self.select(None, false);
        }
        if self.hover.is_some_and(|h| self.node_state[h] == HIDDEN) {
            self.hover = None;
        }
        if self.target.is_some() {
            self.find_path();
        }
    }

    pub fn set_colour(&mut self, slot: usize, colour: u32) {
        if slot < PALETTE {
            self.palette[slot] = colour & 0x00ff_ffff;
            self.restyle = true;
        }
    }

    // ---- Dragging ---------------------------------------------------------------------------------

    fn links_of(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.around[self.start[i]..self.start[i + 1]].iter().copied()
    }

    fn other(&self, k: usize, i: usize) -> usize {
        let (a, b) = self.graph.ends[k];
        if a as usize == i { b as usize } else { a as usize }
    }

    /// Takes hold of a node: it and its neighbours a step or two out will move, the rest not.
    fn begin_drag(&mut self, node: usize) {
        let mut members = vec![node];
        let mut member = HashMap::from([(node, 1)]);
        let mut next = 0;
        let mut step = vec![0usize];
        while next < members.len() && members.len() < FOLLOWERS {
            let i = members[next];
            let depth = step[next];
            next += 1;
            if depth == 2 {
                continue;
            }
            for k in self.links_of(i).collect::<Vec<_>>() {
                if self.link_state[k] == HIDDEN {
                    continue;
                }
                let j = self.other(k, i);
                if members.len() < FOLLOWERS && !member.contains_key(&j) {
                    members.push(j);
                    member.insert(j, members.len());
                    step.push(depth + 1);
                }
            }
        }
        let mut springs = Vec::new();
        for &i in &members {
            for k in self.links_of(i) {
                let j = self.other(k, i);
                // A link between two members is taken once, from its first end.
                if member.contains_key(&j) && self.graph.ends[k].0 as usize != i {
                    continue;
                }
                let (p, q) = (self.at[i], self.at[j]);
                let length = ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt();
                springs.push((i, j, length));
            }
        }
        let alpha = 0.5;
        let rest = self.repulsion(&members);
        self.drag = Some(Drag {
            node,
            velocity: vec![(0.0, 0.0); members.len()],
            members,
            member,
            springs,
            rest,
            alpha,
            held: true,
        });
        // What the drag moves is drawn wherever it goes, and the boxes of its links are
        // measured again once it is over.
        self.culled = None;
        self.spans_stale = true;
    }

    /// The push of the members on each other, at full strength.
    fn repulsion(&self, members: &[usize]) -> Vec<(f64, f64)> {
        let mut out = vec![(0.0, 0.0); members.len()];
        for a in 0..members.len() {
            for b in a + 1..members.len() {
                let (p, q) = (self.at[members[a]], self.at[members[b]]);
                let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                let force = push(dx, dy, 1.0);
                out[a].0 -= dx * force;
                out[a].1 -= dy * force;
                out[b].0 += dx * force;
                out[b].1 += dy * force;
            }
        }
        out
    }

    fn hold(&mut self, x: f64, y: f64) {
        if let Some(drag) = &mut self.drag {
            drag.held = true;
            drag.alpha = drag.alpha.max(0.3);
            self.at[drag.node] = (x, y);
            self.flags |= changed::MORE;
        }
    }

    fn release(&mut self) {
        if let Some(drag) = &mut self.drag {
            drag.held = false;
        }
    }

    /// One step of the neighbourhood of the dragged node towards rest: links keep the length
    /// they had, members push each other apart as they did, and the rest of the graph stays.
    fn relax(&mut self) {
        let Some(mut drag) = self.drag.take() else {
            return;
        };
        if !drag.held {
            drag.alpha *= 0.9;
        }
        let alpha = drag.alpha;
        let place = |drag: &Drag, i: usize| drag.member.get(&i).map(|&k| k - 1);
        let degree = |i: usize| (self.start[i + 1] - self.start[i]).max(1) as f64;
        // As in the layout: a node with many links is moved less by each, and of the two ends
        // the one with fewer links moves more. The links of the dragged node pull harder, so
        // that its neighbours follow it.
        for &(i, j, length) in &drag.springs {
            let (p, q) = (self.at[i], self.at[j]);
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let now = (dx * dx + dy * dy).sqrt().max(1e-6);
            let held = i == drag.node || j == drag.node;
            let strength = if held { 0.6 } else { 1.0 / degree(i).min(degree(j)) };
            let pull = (now - length) / now * alpha * strength;
            let share = if i == drag.node {
                1.0
            } else if j == drag.node {
                0.0
            } else {
                degree(i) / (degree(i) + degree(j))
            };
            if let Some(a) = place(&drag, i) {
                drag.velocity[a].0 += dx * pull * (1.0 - share);
                drag.velocity[a].1 += dy * pull * (1.0 - share);
            }
            if let Some(b) = place(&drag, j) {
                drag.velocity[b].0 -= dx * pull * share;
                drag.velocity[b].1 -= dy * pull * share;
            }
        }
        let now = self.repulsion(&drag.members);
        let (mut low, mut high) = (usize::MAX, 0);
        for (a, &i) in drag.members.iter().enumerate() {
            low = low.min(i);
            high = high.max(i + 1);
            if i == drag.node && drag.held {
                drag.velocity[a] = (0.0, 0.0);
                continue;
            }
            drag.velocity[a].0 += (now[a].0 - drag.rest[a].0) * alpha;
            drag.velocity[a].1 += (now[a].1 - drag.rest[a].1) * alpha;
            drag.velocity[a].0 *= 0.6;
            drag.velocity[a].1 *= 0.6;
            // No step longer than a link, whatever the forces: a page never flies off.
            let speed = (drag.velocity[a].0.powi(2) + drag.velocity[a].1.powi(2)).sqrt();
            if speed > self.spacing {
                drag.velocity[a].0 *= self.spacing / speed;
                drag.velocity[a].1 *= self.spacing / speed;
            }
            self.at[i].0 += drag.velocity[a].0;
            self.at[i].1 += drag.velocity[a].1;
        }
        for &i in &drag.members {
            self.out_places[2 * i] = self.at[i].0 as f32;
            self.out_places[2 * i + 1] = self.at[i].1 as f32;
        }
        self.dirty = (self.dirty.0.min(low), self.dirty.1.max(high));
        self.flags |= changed::PLACES;
        if drag.held || drag.alpha > REST * 5.0 {
            self.flags |= changed::MORE;
            self.drag = Some(drag);
        } else {
            // At rest: the tree and the communities learn the new places.
            self.tree = Tree::new(&self.at);
            self.measure_communities();
            self.write_places();
        }
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    // ---- What stands out --------------------------------------------------------------------------

    /// The nodes and links that the lens shows, if a lens is chosen.
    fn lens_sets(&self) -> Option<(Vec<bool>, Vec<bool>)> {
        let (n, m) = (self.n, self.m);
        let visible = |k: usize| self.link_state[k] != HIDDEN;
        let mut nodes = vec![false; n];
        let mut links = vec![false; m];
        let relation = |k: usize| self.graph.relation[k] as usize;
        match self.lens {
            Lens::Everything => return None,
            Lens::RestsOn | Lens::UsedBy => {
                let forward = self.lens == Lens::RestsOn;
                if let Some(s) = self.selected {
                    // The chain from the selected page, along the relations, one way.
                    nodes[s] = true;
                    let mut todo = VecDeque::from([s]);
                    while let Some(i) = todo.pop_front() {
                        for k in self.links_of(i) {
                            let (a, b) = (self.graph.ends[k].0 as usize, self.graph.ends[k].1 as usize);
                            let next = if forward { (a == i).then_some(b) } else { (b == i).then_some(a) };
                            if let (Some(j), true, true) = (next, visible(k), self.rests[relation(k)]) {
                                links[k] = true;
                                if !nodes[j] {
                                    nodes[j] = true;
                                    todo.push_back(j);
                                }
                            }
                        }
                    }
                } else {
                    for k in (0..m).filter(|&k| visible(k) && self.rests[relation(k)]) {
                        links[k] = true;
                        nodes[self.graph.ends[k].0 as usize] = true;
                        nodes[self.graph.ends[k].1 as usize] = true;
                    }
                }
            }
            Lens::Catalogue => {
                nodes = self.graph.family.iter().map(|&family| family != 0).collect();
                for k in (0..m).filter(|&k| visible(k)) {
                    let (a, b) = (self.graph.ends[k].0 as usize, self.graph.ends[k].1 as usize);
                    if self.catalogue[relation(k)] || (nodes[a] && nodes[b]) {
                        links[k] = true;
                        nodes[a] = true;
                        nodes[b] = true;
                    }
                }
            }
            Lens::Open => {
                nodes = self.graph.flags.iter().map(|&flags| flags & OPEN != 0).collect();
                let open = nodes.clone();
                for k in (0..m).filter(|&k| visible(k) && !self.plain[relation(k)]) {
                    let (a, b) = (self.graph.ends[k].0 as usize, self.graph.ends[k].1 as usize);
                    if open[a] || open[b] {
                        links[k] = true;
                        nodes[a] = true;
                        nodes[b] = true;
                    }
                }
            }
        }
        Some((nodes, links))
    }

    /// The pages within `depth` steps of `s`, and the links among them that were walked,
    /// over the links that `allowed` lets through.
    fn near(&self, s: usize, depth: usize, allowed: &dyn Fn(usize) -> bool) -> (Vec<bool>, Vec<bool>) {
        let mut nodes = vec![false; self.n];
        let mut links = vec![false; self.m];
        nodes[s] = true;
        let mut ring = vec![s];
        for _ in 0..depth {
            let mut next = Vec::new();
            for &i in &ring {
                for k in self.links_of(i) {
                    if !allowed(k) {
                        continue;
                    }
                    links[k] = true;
                    let j = self.other(k, i);
                    if !nodes[j] {
                        nodes[j] = true;
                        next.push(j);
                    }
                }
            }
            ring = next;
        }
        (nodes, links)
    }

    /// The shortest path from the selected page to the target, over the links shown.
    fn find_path(&mut self) {
        self.path.clear();
        self.path_links.clear();
        let (Some(s), Some(t)) = (self.selected, self.target) else {
            return;
        };
        let mut came: Vec<Option<usize>> = vec![None; self.n];
        let mut seen = vec![false; self.n];
        seen[s] = true;
        let mut todo = VecDeque::from([s]);
        while let Some(i) = todo.pop_front() {
            if i == t {
                break;
            }
            for k in self.links_of(i) {
                if self.link_state[k] == HIDDEN {
                    continue;
                }
                let j = self.other(k, i);
                if !seen[j] {
                    seen[j] = true;
                    came[j] = Some(k);
                    todo.push_back(j);
                }
            }
        }
        if !seen[t] {
            return;
        }
        let mut i = t;
        self.path.push(t);
        while let Some(k) = came[i] {
            self.path_links.push(k);
            i = self.other(k, i);
            self.path.push(i);
        }
        self.path.reverse();
        self.path_links.reverse();
    }

    /// Works out what is left out, what is dimmed and what stands out, and writes the look of
    /// every dot and line.
    fn style(&mut self) {
        let (n, m) = (self.n, self.m);
        for i in 0..n {
            self.node_state[i] = if self.hidden_kinds[self.graph.kind[i] as usize] {
                HIDDEN
            } else {
                SHOWN
            };
        }
        for k in 0..m {
            let (a, b) = (self.graph.ends[k].0 as usize, self.graph.ends[k].1 as usize);
            let group = self.graph.tables.relations[self.graph.relation[k] as usize].group;
            let hidden = self.node_state[a] == HIDDEN || self.node_state[b] == HIDDEN || self.hidden_groups[group];
            self.link_state[k] = if hidden { HIDDEN } else { SHOWN };
        }
        let lens = self.lens_sets();
        let visible = |state: &[u8], k: usize| state[k] != HIDDEN;
        // What stands out: the path, else what is near the selected page, else the page under
        // the pointer and its neighbours. What the lens does not show is dimmed.
        let focus: Option<(Vec<bool>, Vec<bool>)> = if !self.path.is_empty() {
            let mut nodes = vec![false; n];
            let mut links = vec![false; m];
            self.path.iter().for_each(|&i| nodes[i] = true);
            self.path_links.iter().for_each(|&k| links[k] = true);
            Some((nodes, links))
        } else if let Some(s) = self.selected {
            match (&lens, self.lens) {
                (Some(sets), Lens::RestsOn | Lens::UsedBy) => Some(sets.clone()),
                (Some((nodes, links)), _) if nodes[s] => {
                    let links = links.clone();
                    let state = &self.link_state;
                    Some(self.near(s, self.depth, &|k| visible(state, k) && links[k]))
                }
                _ => {
                    let state = &self.link_state;
                    Some(self.near(s, self.depth, &|k| visible(state, k)))
                }
            }
        } else if let Some(h) = self.hover {
            let state = &self.link_state;
            Some(self.near(h, 1, &|k| visible(state, k)))
        } else {
            None
        };
        let (bright, dim) = match (&focus, &lens) {
            (Some(sets), _) => (Some(sets), Some(sets)),
            (None, Some(sets)) => (None, Some(sets)),
            (None, None) => (None, None),
        };
        for i in 0..n {
            if self.node_state[i] == HIDDEN {
                continue;
            }
            if let Some((nodes, _)) = dim {
                self.node_state[i] = if nodes[i] { SHOWN } else { DIM };
            }
            if let Some((nodes, _)) = bright
                && nodes[i]
            {
                self.node_state[i] = BRIGHT;
            }
        }
        for k in 0..m {
            if self.link_state[k] == HIDDEN {
                continue;
            }
            if let Some((_, links)) = dim {
                self.link_state[k] = if links[k] { SHOWN } else { DIM };
            }
            if let Some((_, links)) = bright
                && links[k]
            {
                self.link_state[k] = BRIGHT;
            }
        }
        self.write_looks();
    }

    fn write_looks(&mut self) {
        let (n, m, c) = (self.n, self.m, self.middle.len());
        let p = &self.palette;
        let catalogue = self.lens == Lens::Catalogue;
        let groups = self.graph.tables.groups.len().max(1);
        self.node_looks.resize(NODE_WORDS * (n + c), 0);
        for i in 0..n {
            let colour = if catalogue && self.graph.family[i] != 0 {
                p[GROUPS + (self.graph.family[i] as usize - 1) % groups.min(PALETTE - GROUPS)]
            } else {
                p[self.colour[self.graph.kind[i] as usize]]
            };
            let alpha = match self.node_state[i] {
                HIDDEN => 0.0,
                DIM => 0.13,
                _ => 1.0,
            };
            let o = NODE_WORDS * i;
            self.node_looks[o] = rgba(colour, alpha);
            self.node_looks[o + 1] = self.radius[i].to_bits();
            self.node_looks[o + 2] = self.ring(i).to_bits();
            self.node_looks[o + 3] = i as u32;
        }
        for k in 0..c {
            let o = NODE_WORDS * (n + k);
            self.node_looks[o] = rgba(p[MUTED], 0.12);
            self.node_looks[o + 1] = (self.reach[k] as f32).to_bits();
            self.node_looks[o + 2] = 1.0f32.to_bits();
            self.node_looks[o + 3] = (n + k) as u32;
        }
        self.link_looks.resize(LINK_WORDS * (m + self.bridges.len()), 0);
        for k in 0..m {
            let relation = self.graph.relation[k] as usize;
            let group = self.graph.tables.relations[relation].group;
            let plain = self.plain[relation];
            let colour = if plain {
                p[LINE]
            } else {
                p[GROUPS + group.min(PALETTE - GROUPS - 1)]
            };
            let on_path = self.link_state[k] == BRIGHT && !self.path.is_empty();
            let (alpha, width) = match self.link_state[k] {
                HIDDEN => (0.0, 0.0),
                DIM => (0.05, 1.0),
                BRIGHT if on_path => (1.0, 3.0),
                BRIGHT => (0.95, 1.8),
                _ if plain => (0.55, 1.0),
                _ => (0.5, 1.0),
            };
            // A plain link that stands out takes the colour of the ink, which shows on any
            // background.
            let colour = if plain && self.link_state[k] == BRIGHT { p[MUTED] } else { colour };
            self.link_looks[LINK_WORDS * k] = rgba(colour, alpha);
            self.link_looks[LINK_WORDS * k + 1] = (width as f32).to_bits();
        }
        // A link between two communities stands for the links between their pages that are
        // shown: under a lens or a focus, only those that the lens or the focus shows.
        let mut shown = vec![0usize; self.bridges.len()];
        for k in 0..m {
            let b = self.bridge_of[k];
            if b != u32::MAX && matches!(self.link_state[k], SHOWN | BRIGHT) {
                shown[b as usize] += 1;
            }
        }
        for (b, &count) in shown.iter().enumerate() {
            let o = LINK_WORDS * (m + b);
            let alpha = if count == 0 { 0.0 } else { 0.35 };
            self.link_looks[o] = rgba(p[MUTED], alpha);
            self.link_looks[o + 1] = ((1.0 + (count.max(1) as f32).ln()).min(7.0)).to_bits();
        }
        // The buffers drawn are written again from these with the next frame.
        self.refill = true;
    }

    /// Whether the buffers drawn still serve the view: the view lies within the part of the
    /// plane they were written for, and is not much closer than it was then.
    fn culled_for_view(&self) -> bool {
        let Some((rect, zoom)) = self.culled else {
            return false;
        };
        let (w, h) = self.screen;
        let c = self.camera;
        let (hw, hh) = (w / 2.0 / c.zoom, h / 2.0 / c.zoom);
        c.x - hw >= rect[0] && c.x + hw <= rect[2] && c.y - hh >= rect[1] && c.y + hh <= rect[3] && c.zoom <= 2.0 * zoom
    }

    /// Chooses what is drawn: the dots and the lines in the view and half a picture around
    /// it, so that a small move of the view needs no new buffers. A line is kept if one of its
    /// ends is kept or it may cross that part of the plane. The communities and the links
    /// between them are always kept, and so is what a drag moves. What is hidden is drawn
    /// with no colour, so a change of the filters needs no new choice.
    fn cull(&mut self) {
        let (n, m) = (self.n, self.m);
        let (w, h) = self.screen;
        let camera = self.camera;
        let rect = [
            camera.x - w / camera.zoom,
            camera.y - h / camera.zoom,
            camera.x + w / camera.zoom,
            camera.y + h / camera.zoom,
        ];
        // How far past its middle the largest dot reaches, with its ring and edge.
        let largest = self.radius.iter().fold(0.0f32, |a, &r| a.max(r));
        let pad = (f64::from(largest) * self.dot() + 6.0) / camera.zoom;
        let inside = |(x, y): (f64, f64)| x >= rect[0] - pad && x <= rect[2] + pad && y >= rect[1] - pad && y <= rect[3] + pad;
        let mut keep: Vec<bool> = self.at[..n].iter().map(|&p| inside(p)).collect();
        if let Some(drag) = &self.drag {
            for &i in &drag.members {
                keep[i] = true;
            }
        }
        self.kept_nodes.clear();
        self.kept_nodes.extend((0..n as u32).filter(|&i| keep[i as usize]));
        // A link is near if the box it spans meets the part of the plane, which it does if
        // one of its ends is there. While a drag goes on, the boxes of the links of what it
        // moves are out of date, and those links are kept for their ends.
        if self.spans_stale && self.drag.is_none() {
            self.measure_spans();
        }
        let r = [rect[0] - pad, rect[1] - pad, rect[2] + pad, rect[3] + pad].map(|v| v as f32);
        let dragging = self.drag.is_some();
        self.kept_links.clear();
        self.kept_links.extend((0..m as u32).filter(|&k| {
            let s = &self.spans[k as usize];
            let near = (s[0] <= r[2]) & (s[2] >= r[0]) & (s[1] <= r[3]) & (s[3] >= r[1]);
            near || (dragging && {
                let (a, b) = self.graph.ends[k as usize];
                keep[a as usize] || keep[b as usize]
            })
        }));
        self.culled = Some((rect, camera.zoom));
        self.refill = true;
    }

    /// Measures the box of the plane that each link spans.
    fn measure_spans(&mut self) {
        let at = &self.at;
        self.spans.clear();
        self.spans.extend(self.graph.ends.iter().map(|&(a, b)| {
            let (p, q) = (at[a as usize], at[b as usize]);
            [p.0.min(q.0), p.1.min(q.1), p.0.max(q.0), p.1.max(q.1)].map(|v| v as f32)
        }));
        self.spans_stale = false;
    }

    /// Writes the buffers that are drawn from the looks of what is chosen.
    fn fill(&mut self) {
        self.refill = false;
        let (n, m, c) = (self.n, self.m, self.middle.len());
        if self.kept_nodes.len() == n && self.kept_links.len() == m {
            // Everything is near the view: the buffers are the looks as they are.
            self.out_nodes.clone_from(&self.node_looks);
            self.out_ends.clone_from(&self.all_ends);
            self.out_links.clone_from(&self.link_looks);
            for (i, slot) in self.slot.iter_mut().enumerate() {
                *slot = i as u32;
            }
        } else {
            self.out_nodes.clear();
            self.slot.fill(u32::MAX);
            for i in self.kept_nodes.iter().map(|&i| i as usize).chain(n..n + c) {
                self.slot[i] = (self.out_nodes.len() / NODE_WORDS) as u32;
                self.out_nodes
                    .extend_from_slice(&self.node_looks[NODE_WORDS * i..NODE_WORDS * (i + 1)]);
            }
            self.out_ends.clear();
            self.out_links.clear();
            let bridges = m..self.all_ends.len() / 2;
            for k in self.kept_links.iter().map(|&k| k as usize).chain(bridges) {
                self.out_ends.extend_from_slice(&self.all_ends[2 * k..2 * k + 2]);
                self.out_links
                    .extend_from_slice(&self.link_looks[LINK_WORDS * k..LINK_WORDS * (k + 1)]);
            }
        }
        self.flags |= changed::NODES | changed::LINKS;
    }

    // ---- A frame ----------------------------------------------------------------------------------

    /// Advances what moves, works out what changed, and writes the numbers of the view and the
    /// names to draw. `now` is the time in milliseconds. Returns what changed (see [`changed`]).
    pub fn frame(&mut self, now: f64) -> u32 {
        if let Some(flight) = &mut self.flight {
            if flight.start.is_nan() {
                flight.start = now;
            }
            let t = ((now - flight.start) / FLIGHT).clamp(0.0, 1.0);
            let ease = t * t * (3.0 - 2.0 * t);
            let (from, to) = (flight.from, flight.to);
            let zoom = (from.zoom.ln() + (to.zoom.ln() - from.zoom.ln()) * ease).exp();
            self.camera = Camera {
                x: from.x + (to.x - from.x) * ease,
                y: from.y + (to.y - from.y) * ease,
                zoom,
            };
            if t >= 1.0 {
                self.flight = None;
            } else {
                self.flags |= changed::MORE;
            }
        }
        if self.drag.is_some() {
            self.relax();
            self.relax();
        }
        if self.restyle {
            self.restyle = false;
            self.rering.clear();
            self.style();
        } else if !self.rering.is_empty() {
            // Only the pointer moved, from one page to another, while a page is selected: what
            // stands out stays, and only the rings of the two pages change.
            for i in std::mem::take(&mut self.rering) {
                let ring = self.ring(i).to_bits();
                if let Some(word) = self.node_looks.get_mut(NODE_WORDS * i + 2) {
                    *word = ring;
                }
                let slot = self.slot[i] as usize;
                if let Some(word) = self.out_nodes.get_mut(NODE_WORDS * slot + 2) {
                    *word = ring;
                }
            }
            self.flags |= changed::NODES;
        }
        if !self.culled_for_view() {
            self.cull();
        }
        if self.refill {
            self.fill();
        }
        self.write_view();
        self.choose_names();
        self.write_hover();
        std::mem::take(&mut self.flags)
    }

    /// The numbers of the view for the shaders.
    fn write_view(&mut self) {
        let detail = self.detail();
        let c = self.camera;
        self.out_view = [
            c.x as f32,
            c.y as f32,
            c.zoom as f32,
            self.screen.0 as f32,
            self.screen.1 as f32,
            self.ratio as f32,
            // How strongly the pages, their links and the communities are drawn.
            (0.5 + 0.5 * detail) as f32,
            (0.2 + 0.8 * detail) as f32,
            (1.0 - detail) as f32,
            self.dot() as f32,
            self.n as f32,
            self.m as f32,
            TEXTURE_WIDTH as f32,
            detail as f32,
            0.0,
            0.0,
        ];
    }

    /// The box round the page under the pointer, for the link that the page lays over it.
    fn write_hover(&mut self) {
        self.out_hover = [0.0; 4];
        if let Some(i) = self.hover {
            let (x, y) = self.screen_of(self.at[i]);
            let r = self.screen_radius(i) + 3.0;
            let half = r.max(f64::from(self.width[i]) / 2.0 + 2.0);
            self.out_hover = [(x - half) as f32, (y - r) as f32, (2.0 * half) as f32, (2.0 * r + 17.0) as f32];
        }
    }

    /// Chooses the names to draw: those of the pages that matter most and of the communities,
    /// where they have room. A name must not cover another.
    fn choose_names(&mut self) {
        self.out_labels.clear();
        self.boxes.clear();
        let (w, h) = self.screen;
        let columns = (w / CELL) as usize + 1;
        let rows = (h / CELL) as usize + 1;
        if self.grid_size != (columns, rows) {
            self.grid = vec![Vec::new(); columns * rows];
            self.grid_size = (columns, rows);
        }
        for cell in &mut self.grid {
            cell.clear();
        }
        let detail = self.detail();
        let budget = ((w * h / 6500.0) as usize).clamp(20, 320);
        // First what the reader is looking at: the selected page, the page under the pointer,
        // the path and the target.
        let mut first: Vec<usize> = Vec::new();
        first.extend(self.selected);
        first.extend(self.hover);
        first.extend(self.target);
        first.extend(self.path.iter().copied());
        for &i in &first {
            if self.node_state[i] != HIDDEN {
                self.place_name(i, style::STRONG, 1.0, true);
            }
        }
        // The communities, where the pages are not shown.
        let far = 1.0 - detail;
        if far > 0.25 {
            let mut communities: Vec<usize> = (0..self.middle.len()).collect();
            communities.sort_by_key(|&k| (std::cmp::Reverse(self.size[k]), k));
            for k in communities {
                if self.size[k] < 3 || self.out_labels.len() / LABEL_WORDS >= budget {
                    continue;
                }
                let head = self.graph.heads[k] as usize;
                if self.node_state[head] == HIDDEN {
                    continue;
                }
                let (x, y) = self.screen_of(self.middle[k]);
                // A community too small on the screen to hold its name goes without.
                if self.reach[k] * self.camera.zoom < 14.0 {
                    continue;
                }
                let text = f64::from(self.width[head]) * 1.2 + 6.5 * (self.size[k].ilog10() as f64 + 3.0);
                let b = [x - text / 2.0 - 2.0, y - 9.0, x + text / 2.0 + 2.0, y + 7.0];
                // A name that the edge of the picture would cut goes without.
                if b[0] < 0.0 || b[2] > w || b[1] < 0.0 || b[3] > h || self.clashes(b) {
                    continue;
                }
                self.keep_box(self.n + k, b);
                self.out_labels.extend([
                    (x as f32).to_bits(),
                    ((y + 4.0) as f32).to_bits(),
                    head as u32,
                    style::COMMUNITY | (((far * 1.4).min(1.0) * 255.0) as u32) << 8,
                    self.size[k] as u32,
                ]);
            }
        }
        // The pages, from the most important down, once they are shown.
        if detail > 0.3 {
            let alpha = smooth(0.3, 0.7, detail);
            let mut tried = 0;
            for o in 0..self.order.len() {
                if self.out_labels.len() / LABEL_WORDS >= budget || tried > 6 * budget {
                    break;
                }
                let i = self.order[o];
                let state = self.node_state[i];
                if state == HIDDEN || state == DIM {
                    continue;
                }
                let (x, y) = self.screen_of(self.at[i]);
                if x < -100.0 || x > w + 100.0 || y < -20.0 || y > h + 20.0 {
                    continue;
                }
                tried += 1;
                let style = if state == BRIGHT { style::STRONG } else { style::NORMAL };
                self.place_name(i, style, alpha, false);
            }
        }
    }

    /// Writes the name of page `i` under its dot, if it has room or `always`.
    fn place_name(&mut self, i: usize, style: u32, alpha: f64, always: bool) {
        if self.boxes.iter().any(|&(k, _)| k == i) {
            return;
        }
        let (x, y) = self.screen_of(self.at[i]);
        let (w, h) = self.screen;
        if x < -100.0 || x > w + 100.0 || y < -30.0 || y > h + 30.0 {
            return;
        }
        let r = self.screen_radius(i);
        let half = f64::from(self.width[i]) / 2.0 + 2.0;
        let b = [x - half, y + r + 1.0, x + half, y + r + 15.0];
        if !always && self.clashes(b) {
            return;
        }
        self.keep_box(i, b);
        self.out_labels.extend([
            (x as f32).to_bits(),
            ((y + r + 12.0) as f32).to_bits(),
            i as u32,
            style | ((alpha.clamp(0.0, 1.0) * 255.0) as u32) << 8,
            0,
        ]);
    }

    fn cells(&self, b: [f64; 4]) -> impl Iterator<Item = usize> + use<> {
        let (columns, rows) = self.grid_size;
        let clamp = |value: f64, most: usize| ((value / CELL).floor().max(0.0) as usize).min(most - 1);
        let (x0, x1) = (clamp(b[0], columns), clamp(b[2], columns));
        let (y0, y1) = (clamp(b[1], rows), clamp(b[3], rows));
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| y * columns + x))
    }

    fn clashes(&self, b: [f64; 4]) -> bool {
        self.cells(b).any(|cell| {
            self.grid[cell].iter().any(|&k| {
                let o = self.boxes[k as usize].1;
                b[0] < o[2] && o[0] < b[2] && b[1] < o[3] && o[1] < b[3]
            })
        })
    }

    fn keep_box(&mut self, i: usize, b: [f64; 4]) {
        let k = self.boxes.len() as u32;
        self.boxes.push((i, b));
        for cell in self.cells(b).collect::<Vec<_>>() {
            self.grid[cell].push(k);
        }
    }

    /// The names that were chosen in the last frame: which node and where, in CSS pixels.
    pub fn names(&self) -> impl Iterator<Item = (usize, f32, f32, u32)> + '_ {
        self.out_labels
            .chunks(LABEL_WORDS)
            .map(|l| (l[2] as usize, f32::from_bits(l[0]), f32::from_bits(l[1]), l[3]))
    }

    // ---- In words -------------------------------------------------------------------------------

    /// The pages linked with the selected one, under the name of the relation: one line for
    /// each relation, the name and then the numbers of the pages, in the order of their names.
    pub fn links_text(&self) -> String {
        let Some(s) = self.selected else {
            return String::new();
        };
        let mut found: Vec<(usize, bool, usize)> = Vec::new();
        for k in self.links_of(s) {
            let j = self.other(k, s);
            if self.link_state[k] == HIDDEN {
                continue;
            }
            found.push((self.graph.relation[k] as usize, self.graph.ends[k].0 as usize == s, j));
        }
        found.sort_by(|a, b| {
            (a.0, !a.1)
                .cmp(&(b.0, !b.1))
                .then_with(|| self.graph.labels[a.2].to_lowercase().cmp(&self.graph.labels[b.2].to_lowercase()))
        });
        let mut out = String::new();
        let mut last: Option<String> = None;
        for (relation, outward, j) in found {
            let heading = self.relation_words(relation, outward);
            if last.as_ref() != Some(&heading) {
                if last.is_some() {
                    out.push('\n');
                }
                out.push_str(&heading);
                out.push('\t');
                last = Some(heading);
            } else {
                out.push(' ');
            }
            out.push_str(&j.to_string());
        }
        out
    }

    /// The name of a relation as seen from one end: from the note that declares it, or from
    /// the other.
    fn relation_words(&self, relation: usize, outward: bool) -> String {
        let r = &self.graph.tables.relations[relation];
        match (outward, r.inverse.is_empty()) {
            (true, _) => r.label.clone(),
            (false, false) => r.inverse.clone(),
            (false, true) => format!("{} (from the other page)", r.label),
        }
    }

    /// The path, a line for each step: the relation that leads to the page, and the page. The
    /// first line names the page where it starts. Empty when there is no path; `none`, a tab and
    /// the target when the target cannot be reached over the links shown.
    pub fn path_text(&self) -> String {
        if let (Some(t), true) = (self.target, self.path.is_empty()) {
            return format!("none\t{t}");
        }
        let mut out = String::new();
        for (step, &i) in self.path.iter().enumerate() {
            if step == 0 {
                out.push_str(&format!("\t{i}"));
                continue;
            }
            let k = self.path_links[step - 1];
            let previous = self.path[step - 1];
            let words = self.relation_words(self.graph.relation[k] as usize, self.graph.ends[k].0 as usize == previous);
            out.push_str(&format!("\n{words}\t{i}"));
        }
        out
    }

    /// What the address keeps: the selected page, the target of the path, the lens, the depth
    /// and what is left out, as a query.
    pub fn state(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(s) = self.selected {
            parts.push(format!("at={}", self.graph.slugs[s]));
        }
        if let Some(t) = self.target {
            parts.push(format!("to={}", self.graph.slugs[t]));
        }
        if self.lens != Lens::Everything {
            parts.push(format!("lens={}", self.lens.key()));
        }
        if self.depth != 1 {
            parts.push(format!("depth={}", self.depth));
        }
        let hidden = |hidden: &[bool], keys: Vec<&str>| {
            hidden
                .iter()
                .zip(keys)
                .filter(|(h, _)| **h)
                .map(|(_, key)| key.to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        let kinds = hidden(&self.hidden_kinds, self.graph.tables.kinds.iter().map(|k| k.key.as_str()).collect());
        if !kinds.is_empty() {
            parts.push(format!("hide={kinds}"));
        }
        let groups = hidden(
            &self.hidden_groups,
            self.graph.tables.groups.iter().map(|g| g.key.as_str()).collect(),
        );
        if !groups.is_empty() {
            parts.push(format!("without={groups}"));
        }
        parts.join("&")
    }

    /// Takes over what an address keeps. What it does not know is passed over.
    pub fn restore(&mut self, query: &str) {
        let mut at = None;
        let mut to = None;
        for part in query.trim_start_matches('?').split('&') {
            let (name, value) = part.split_once('=').unwrap_or((part, ""));
            match name {
                "at" => at = self.slug.get(value).copied(),
                "to" => to = self.slug.get(value).copied(),
                "lens" => {
                    if let Some(lens) = Lens::ALL.into_iter().find(|lens| lens.key() == value && !value.is_empty()) {
                        self.set_lens(lens);
                    }
                }
                "depth" => {
                    if let Ok(depth) = value.parse() {
                        self.set_depth(depth);
                    }
                }
                "hide" => {
                    for key in value.split(',') {
                        if let Some(k) = self.graph.tables.kind(key) {
                            self.show_kind(k, false);
                        }
                    }
                }
                "without" => {
                    for key in value.split(',') {
                        if let Some(g) = self.graph.tables.group(key) {
                            self.show_group(g, false);
                        }
                    }
                }
                _ => {}
            }
        }
        self.style();
        if let Some(i) = at {
            self.select(Some(i), false);
            let zoom = self.clamp_zoom(self.detail_zoom(0.9)).max(self.camera.zoom);
            self.camera = Camera {
                x: self.at[i].0,
                y: self.at[i].1,
                zoom,
            };
            if to.is_some() {
                self.set_target(to);
                if let Some(flight) = self.flight.take() {
                    self.camera = flight.to;
                }
            }
        }
    }

    /// The pages whose names match what was typed: those that the search of the site found,
    /// given by their addresses, first; then those whose names start with it or contain it.
    /// At most `limit`, and none that is left out.
    pub fn find(&self, query: &str, addresses: &[String], limit: usize) -> Vec<usize> {
        let mut found: Vec<usize> = Vec::new();
        for address in addresses {
            let slug = address.trim_start_matches("wiki/").trim_end_matches('/');
            let slug = if address.is_empty() { "" } else { slug };
            if let Some(&i) = self.slug.get(slug)
                && self.node_state[i] != HIDDEN
                && !found.contains(&i)
            {
                found.push(i);
            }
        }
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            found.truncate(limit);
            return found;
        }
        let mut ranked: Vec<(usize, usize)> = Vec::new();
        for (i, label) in self.graph.labels.iter().enumerate() {
            if self.node_state[i] == HIDDEN || found.contains(&i) {
                continue;
            }
            let lower = label.to_lowercase();
            let rank = if lower == query {
                0
            } else if lower.starts_with(&query) {
                1
            } else if lower.contains(&format!(" {query}")) {
                2
            } else if lower.contains(&query) {
                3
            } else {
                continue;
            };
            ranked.push((rank, i));
        }
        let degree = |i: usize| self.start[i + 1] - self.start[i];
        ranked.sort_by(|a, b| a.0.cmp(&b.0).then(degree(b.1).cmp(&degree(a.1))).then(a.1.cmp(&b.1)));
        found.extend(ranked.into_iter().map(|(_, i)| i));
        found.truncate(limit);
        found
    }

    /// The palette: for each place, the name of the colour in the stylesheet. A name that
    /// starts with `--` is a property of the page; any other is a class whose `--c` is the
    /// colour.
    pub fn palette_text(&self) -> String {
        let mut out = vec![
            format!("{BACKGROUND}\t--bg"),
            format!("{INK}\t--fg"),
            format!("{MUTED}\t--muted"),
            format!("{LINE}\t--border"),
            format!("{ACCENT}\t--link"),
        ];
        for (k, colour) in self.colours.iter().enumerate().take(GROUPS - COLOURS) {
            out.push(format!("{}\tg-{colour}", COLOURS + k));
        }
        for (g, group) in self.graph.tables.groups.iter().enumerate().take(PALETTE - GROUPS) {
            out.push(format!("{}\tgr-{}", GROUPS + g, group.key));
        }
        out.join("\n")
    }
}

/// The view shows the communities alone while a page is nearer to the next page on the screen
/// than the first number of pixels, and the pages alone from the second.
const DETAIL: (f64, f64) = (6.0, 18.0);

/// How far a page typically is from the nearest other page: the middle of that distance over
/// a sample of up to two thousand pages.
fn spacing(at: &[(f64, f64)], tree: &Tree) -> f64 {
    let n = at.len();
    if n < 2 {
        return 95.0;
    }
    let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in at {
        (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
    }
    let guess = ((right - left).max(1.0) * (bottom - top).max(1.0) / n as f64).sqrt();
    let mut found: Vec<f64> = (0..n)
        .step_by((n / 2000).max(1))
        .map(|i| {
            let (x, y) = at[i];
            let mut reach = guess;
            loop {
                let mut best = f64::MAX;
                tree.within((x - reach, y - reach), (x + reach, y + reach), |j| {
                    if j != i {
                        best = best.min(((at[j].0 - x).powi(2) + (at[j].1 - y).powi(2)).sqrt());
                    }
                });
                if best <= reach || reach > 1e9 {
                    return best.min(reach);
                }
                reach *= 2.0;
            }
        })
        .collect();
    found.sort_by(f64::total_cmp);
    found[found.len() / 2].max(1.0)
}

/// Colours until the page gives those of its stylesheet: the light scheme.
fn default_palette() -> [u32; PALETTE] {
    let mut palette = [0x0088_8888; PALETTE];
    let rgb = |hex: u32| ((hex & 0xff) << 16) | (hex & 0xff00) | ((hex >> 16) & 0xff);
    palette[BACKGROUND] = rgb(0xffffff);
    palette[INK] = rgb(0x202122);
    palette[MUTED] = rgb(0x54595d);
    palette[LINE] = rgb(0xc8ccd1);
    palette[ACCENT] = rgb(0x3366cc);
    for (k, hex) in [0x257de0, 0xf47230, 0x00b894, 0x868c94].into_iter().enumerate() {
        palette[COLOURS + k] = rgb(hex);
    }
    palette
}

#[cfg(test)]
pub(crate) mod tests_support {
    use crate::data::Graph;
    use crate::layout;
    use crate::synthetic;

    /// A laid out graph of the given size.
    pub(crate) fn laid_out(nodes: usize, links: usize) -> Graph {
        let mut graph = synthetic::wiki_like(nodes, links, &synthetic::tables());
        let may: Vec<bool> = graph.kind.iter().map(|&k| k == 0 || k == 1).collect();
        layout::finish(&mut graph, &may);
        graph
    }
}

#[cfg(test)]
mod tests {
    use super::tests_support::laid_out;
    use super::*;

    fn explorer(nodes: usize, links: usize) -> Explorer {
        let mut e = Explorer::new(laid_out(nodes, links));
        e.resize(1200.0, 800.0, 1.0);
        e.fit();
        e.frame(0.0);
        e
    }

    #[test]
    fn the_buffers_hold_every_page_link_and_community() {
        let mut e = explorer(800, 2400);
        let (n, m, c) = (e.nodes(), e.links(), e.communities());
        assert!(c > 1);
        assert_eq!(e.out_places.len() % (2 * TEXTURE_WIDTH), 0);
        assert!(e.out_places.len() >= 2 * (n + c));
        assert_eq!(e.out_nodes.len(), NODE_WORDS * (n + c));
        assert_eq!(e.out_ends.len(), 2 * e.out_links.len() / LINK_WORDS);
        assert!(e.out_ends.len() >= 2 * m);
        // The place of a page in the texture is its place in the plane.
        assert_eq!(e.out_places[2 * 5], e.graph.at[5].0);
        // Moving the view changes no buffer, only the numbers of the view.
        let before = (e.out_nodes.clone(), e.out_links.clone());
        e.pan(30.0, -12.0);
        let flags = e.frame(16.0);
        assert_eq!(flags & (changed::NODES | changed::LINKS | changed::PLACES), 0);
        assert_eq!((e.out_nodes.clone(), e.out_links.clone()), before);
        assert_eq!(e.out_view[0], e.camera().x as f32);
    }

    #[test]
    fn a_close_view_draws_only_what_is_near_it() {
        let mut e = explorer(3000, 10000);
        let (n, m, c) = (e.nodes(), e.links(), e.communities());
        let i = e.order[0];
        e.camera = Camera {
            x: e.place(i).0,
            y: e.place(i).1,
            zoom: e.clamp_zoom(e.detail_zoom(1.0) * 2.0),
        };
        assert!(e.frame(0.0) & changed::NODES != 0);
        let drawn_nodes: Vec<u32> = e.out_nodes.chunks(NODE_WORDS).map(|look| look[3]).collect();
        let drawn_links: std::collections::HashSet<(u32, u32)> = e.out_ends.chunks(2).map(|ends| (ends[0], ends[1])).collect();
        assert_eq!(e.out_ends.len() / 2, e.out_links.len() / LINK_WORDS);
        // No page more than a picture away from the view is drawn, and there are such pages.
        let (w, h) = e.screen;
        let far: Vec<usize> = (0..n)
            .filter(|&j| {
                let (x, y) = e.screen_of(e.place(j));
                !(-w..=2.0 * w).contains(&x) || !(-h..=2.0 * h).contains(&y)
            })
            .collect();
        assert!(far.len() > n / 4, "{} of {n} far away", far.len());
        assert!(far.iter().all(|&j| e.slot[j] == u32::MAX));
        assert!(drawn_nodes.len() < n + c - far.len() + 1);
        // Every page on the picture, and every community, is drawn, with its own look.
        for j in 0..n {
            let (x, y) = e.screen_of(e.place(j));
            if (0.0..=w).contains(&x) && (0.0..=h).contains(&y) {
                let slot = e.slot[j] as usize;
                assert_eq!(drawn_nodes.get(slot), Some(&(j as u32)), "page {j} at {x}, {y}");
                assert_eq!(
                    e.out_nodes[NODE_WORDS * slot..NODE_WORDS * (slot + 1)],
                    e.node_looks[NODE_WORDS * j..NODE_WORDS * (j + 1)]
                );
            }
        }
        assert!((n..n + c).all(|k| drawn_nodes.contains(&(k as u32))));
        // Every link that crosses the picture is drawn, even with both ends off it.
        for k in 0..m {
            let (a, b) = e.graph.ends[k];
            let (p, q) = (e.screen_of(e.place(a as usize)), e.screen_of(e.place(b as usize)));
            let crosses = (0..=20).any(|t| {
                let t = f64::from(t) / 20.0;
                let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                (0.0..=w).contains(&x) && (0.0..=h).contains(&y)
            });
            if crosses {
                assert!(drawn_links.contains(&(a, b)), "link {k}");
            }
        }
        // A small move needs no new buffers; going far does, and the whole graph draws all.
        let before = e.out_nodes.len();
        e.pan(40.0, 25.0);
        assert_eq!(e.frame(16.0) & (changed::NODES | changed::LINKS), 0);
        assert_eq!(e.out_nodes.len(), before);
        e.pan(3.0 * w, 0.0);
        assert!(e.frame(32.0) & changed::NODES != 0);
        e.fit();
        e.frame(48.0);
        assert_eq!(e.out_nodes.len(), NODE_WORDS * (n + c));
        assert_eq!(e.out_ends.len(), 2 * (m + e.bridges.len()));
    }

    #[test]
    fn the_whole_graph_shows_communities_and_a_close_view_its_pages() {
        let mut e = explorer(3000, 10000);
        assert!(e.detail() < 0.3, "detail {}", e.detail());
        // Far out, the names are those of communities.
        let names: Vec<u32> = e.names().map(|(_, _, _, style)| style & 0xff).collect();
        assert!(!names.is_empty() && names.iter().all(|&s| s == style::COMMUNITY), "{names:?}");
        // Far out, a page with few links is too small to point at, and a click there goes
        // into its community; a page with many links can still be pointed at.
        e.camera.zoom = e.clamp_zoom(e.detail_zoom(0.0) * 0.9);
        e.frame(0.0);
        assert_eq!(e.detail(), 0.0);
        {
            let small = (0..e.nodes()).find(|&i| e.screen_radius(i) < 2.5).unwrap();
            let (x, y) = e.screen_of(e.place(small));
            assert_ne!(e.node_at(x, y), Some(small));
            e.pointer_move(1, x, y, false);
            assert_eq!(e.hover(), e.node_at(x, y));
            let before = e.camera();
            e.pointer_down(1, x, y, false, false);
            e.pointer_up(1, false);
            if e.hover().is_none() {
                assert!(e.selected().is_none());
                e.frame(0.0);
                e.frame(1000.0);
                assert!(e.camera().zoom > before.zoom, "the click went into the community");
            }
            let big = e.order[0];
            if e.screen_radius(big) >= 2.5 {
                let (x, y) = e.screen_of(e.place(big));
                assert_eq!(e.node_at(x, y), Some(big));
            }
            e.select(None, false);
            e.camera = before;
        }
        // Close in, they are those of pages.
        let middle = e.place(e.order[0]);
        e.camera = Camera {
            x: middle.0,
            y: middle.1,
            zoom: e.clamp_zoom(e.detail_zoom(1.0)),
        };
        e.frame(32.0);
        assert!(e.detail() > 0.99);
        let names: Vec<u32> = e.names().map(|(_, _, _, style)| style & 0xff).collect();
        assert!(names.len() > 5 && names.iter().all(|&s| s != style::COMMUNITY));
    }

    #[test]
    fn names_do_not_cover_each_other() {
        let mut e = explorer(3000, 10000);
        for zoom in [0.05, 0.12, 0.3, 0.8] {
            e.camera.zoom = e.clamp_zoom(zoom);
            e.frame(0.0);
            let boxes = &e.boxes;
            let (w, h) = e.screen;
            for a in 0..boxes.len() {
                // The name of a community is whole on the picture.
                let p = boxes[a].1;
                if boxes[a].0 >= e.n {
                    assert!(p[0] >= 0.0 && p[2] <= w && p[1] >= 0.0 && p[3] <= h, "{p:?}");
                }
                for b in a + 1..boxes.len() {
                    let (p, q) = (boxes[a].1, boxes[b].1);
                    let overlap = p[0] < q[2] && q[0] < p[2] && p[1] < q[3] && q[1] < p[3];
                    assert!(!overlap, "zoom {zoom}: {:?} and {:?}", boxes[a], boxes[b]);
                }
            }
        }
    }

    #[test]
    fn the_page_under_the_pointer_is_found_and_selected() {
        let mut e = explorer(800, 2400);
        let i = e.order[3];
        e.camera = Camera {
            x: e.place(i).0,
            y: e.place(i).1,
            zoom: 1.0,
        };
        e.frame(0.0);
        // The middle of the picture is the page.
        assert_eq!(e.node_at(600.0, 400.0), Some(i));
        assert_eq!(e.node_at(600.0 + e.screen_radius(i) + 1.0, 400.0), Some(i));
        // Far from every page there is none.
        e.camera.x += 1e6;
        assert_eq!(e.node_at(600.0, 400.0), None);
        e.camera.x -= 1e6;
        // A click selects it, and a second click opens it.
        e.pointer_move(1, 600.0, 400.0, false);
        assert_eq!(e.hover(), Some(i));
        e.pointer_down(1, 600.0, 400.0, false, false);
        assert_eq!(e.pointer_up(1, false), act::DONE);
        assert_eq!(e.selected(), Some(i));
        assert!(e.frame(0.0) & changed::PANEL != 0);
        e.pointer_down(1, 600.0, 400.0, false, false);
        assert_eq!(e.pointer_up(1, false), act::OPEN);
        // A click with a key that opens the page elsewhere changes nothing here.
        e.pointer_down(1, 600.0, 400.0, false, true);
        assert_eq!(e.pointer_up(1, false), act::NOTHING);
        // With a page selected, pointing at another, here from the panel, rings it and
        // changes nothing else.
        e.frame(0.0);
        let (looks, drawn) = (e.node_looks.clone(), e.out_nodes.clone());
        let j = e.order[7];
        e.point_at(Some(j));
        assert_eq!(e.frame(0.0) & (changed::NODES | changed::LINKS), changed::NODES);
        assert_eq!(f32::from_bits(e.node_looks[NODE_WORDS * j + 2]), 1.5);
        let differ: Vec<usize> = (0..e.nodes())
            .filter(|&k| e.node_looks[NODE_WORDS * k..NODE_WORDS * (k + 1)] != looks[NODE_WORDS * k..NODE_WORDS * (k + 1)])
            .collect();
        assert_eq!(differ, vec![j]);
        // The buffer drawn has the ring too, if it holds the page.
        if e.slot[j] != u32::MAX {
            let slot = e.slot[j] as usize;
            assert_eq!(e.out_nodes[NODE_WORDS * slot + 3], j as u32);
            assert_eq!(f32::from_bits(e.out_nodes[NODE_WORDS * slot + 2]), 1.5);
        }
        e.point_at(None);
        e.frame(0.0);
        assert_eq!((e.node_looks.clone(), e.out_nodes.clone()), (looks, drawn));
        // A page that is left out cannot be pointed at, and stops being selected.
        let kind = e.graph.kind[i] as usize;
        e.show_kind(kind, false);
        assert_eq!(e.node_at(600.0, 400.0), None);
        assert_eq!(e.selected(), None);
    }

    #[test]
    fn dragging_moves_the_neighbourhood_and_nothing_else() {
        let mut e = explorer(3000, 10000);
        let i = e.order[50];
        e.camera = Camera {
            x: e.place(i).0,
            y: e.place(i).1,
            zoom: 1.0,
        };
        e.frame(0.0);
        let before = e.at.clone();
        e.pointer_down(1, 600.0, 400.0, false, false);
        for step in 1..=20 {
            e.pointer_move(1, 600.0 + 6.0 * step as f64, 400.0, false);
            e.frame(16.0 * step as f64);
        }
        assert!(e.dragging());
        // Everything the drag moves is drawn, and every link of it.
        let members = e.drag.as_ref().unwrap().members.clone();
        assert!(members.iter().all(|&k| e.slot[k] != u32::MAX));
        let drawn: std::collections::HashSet<(u32, u32)> = e.out_ends.chunks(2).map(|ends| (ends[0], ends[1])).collect();
        for &k in &members {
            assert!(e.links_of(k).all(|l| drawn.contains(&e.graph.ends[l])));
        }
        // While it is held, the page is where the pointer is.
        assert!((e.at[i].0 - before[i].0 - 120.0).abs() < 1e-6, "{:?} {:?}", e.at[i], before[i]);
        assert!((e.at[i].1 - before[i].1).abs() < 1e-6);
        e.pointer_up(1, false);
        let mut frames = 0;
        while e.dragging() && frames < 1000 {
            e.frame(1000.0 + 16.0 * frames as f64);
            frames += 1;
        }
        assert!(!e.dragging(), "still moving after {frames} frames");
        let moved: Vec<usize> = (0..e.nodes()).filter(|&k| e.at[k] != before[k]).collect();
        // Let go, it settles among its neighbours, still away from where it was.
        assert!(e.at[i].0 - before[i].0 > 40.0, "{:?} {:?}", e.at[i], before[i]);
        assert!(moved.len() > 1 && moved.len() <= FOLLOWERS, "{} moved", moved.len());
        // What moved is near the dragged page: two steps at most.
        let (near, _) = e.near(i, 2, &|_| true);
        assert!(moved.iter().all(|&k| near[k]));
        // Its neighbours followed, on the whole.
        let neighbours: Vec<usize> = e.links_of(i).map(|k| e.other(k, i)).collect();
        let followed = neighbours.iter().map(|&j| e.at[j].0 - before[j].0).sum::<f64>() / neighbours.len() as f64;
        assert!(followed > 5.0, "{followed}");
        // The texture has the new places, and the boxes of the links are measured again.
        assert_eq!(e.out_places[2 * i], e.at[i].0 as f32);
        e.pan(5.0 * e.screen.0, 0.0);
        e.frame(9000.0);
        let k = e.links_of(i).next().unwrap();
        let (a, b) = e.graph.ends[k];
        let (p, q) = (e.at[a as usize], e.at[b as usize]);
        assert_eq!(e.spans[k][0], p.0.min(q.0) as f32);
    }

    #[test]
    fn a_focus_shows_the_pages_within_its_steps() {
        let mut e = explorer(800, 2400);
        let s = e.order[10];
        e.select(Some(s), false);
        e.frame(0.0);
        let bright = |e: &Explorer| (0..e.nodes()).filter(|&i| e.node_state[i] == BRIGHT).count();
        let one = bright(&e);
        assert_eq!(
            one,
            1 + e
                .links_of(s)
                .map(|k| e.other(k, s))
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        );
        e.set_depth(2);
        e.frame(0.0);
        assert!(bright(&e) > one);
        // The rest is dimmed, not left out.
        assert!((0..e.nodes()).any(|i| e.node_state[i] == DIM));
        assert!((0..e.nodes()).all(|i| e.node_state[i] != HIDDEN));
        // The panel lists the linked pages under their relations.
        let text = e.links_text();
        let listed: usize = text.lines().map(|line| line.split('\t').nth(1).unwrap().split(' ').count()).sum();
        assert_eq!(listed, e.links_of(s).count());
    }

    #[test]
    fn a_lens_dims_what_it_does_not_show() {
        let mut e = explorer(800, 2400);
        e.set_lens(Lens::RestsOn);
        e.frame(0.0);
        let uses = e.graph.tables.relation("uses").unwrap() as u8;
        let k = (0..e.links()).find(|&k| e.graph.relation[k] == uses).unwrap();
        assert_eq!(e.link_state[k], SHOWN);
        let link = e.graph.tables.relation("link").unwrap() as u8;
        let plain = (0..e.links()).find(|&k| e.graph.relation[k] == link).unwrap();
        assert_eq!(e.link_state[plain], DIM);
        // A link between two communities is drawn only if a link between their pages is shown.
        let alpha = |e: &Explorer, b: usize| e.link_looks[LINK_WORDS * (e.links() + b)] >> 24;
        for b in 0..e.bridges.len() {
            let shown = (0..e.links()).any(|k| e.bridge_of[k] == b as u32 && matches!(e.link_state[k], SHOWN | BRIGHT));
            assert_eq!(alpha(&e, b) > 0, shown, "bridge {b}");
        }
        e.set_lens(Lens::Everything);
        e.frame(0.0);
        assert!((0..e.bridges.len()).all(|b| alpha(&e, b) > 0));
        e.set_lens(Lens::RestsOn);
        e.frame(0.0);
        // With a statement selected, its chain stands out, one way.
        let (a, b) = (e.graph.ends[k].0 as usize, e.graph.ends[k].1 as usize);
        e.select(Some(a), false);
        e.frame(0.0);
        assert_eq!(e.node_state[b], BRIGHT);
        e.set_lens(Lens::UsedBy);
        e.select(Some(b), false);
        e.frame(0.0);
        assert_eq!(e.node_state[a], BRIGHT);
        // The open problems.
        e.select(None, false);
        e.set_lens(Lens::Open);
        e.frame(0.0);
        let open = (0..e.nodes()).find(|&i| e.graph.flags[i] & OPEN != 0);
        if let Some(open) = open {
            assert_eq!(e.node_state[open], SHOWN);
        }
        assert_eq!(e.state(), "lens=open");
    }

    #[test]
    fn the_shortest_path_is_found_and_named() {
        let mut e = explorer(800, 2400);
        let s = e.order[0];
        let far = (0..e.nodes()).rev().find(|&t| t != s && e.start[t + 1] > e.start[t]).unwrap();
        e.select(Some(s), false);
        e.choose_target(true);
        assert!(e.choosing_target());
        e.set_target(Some(far));
        let path = e.path.clone();
        assert_eq!(path.first(), Some(&s));
        assert_eq!(path.last(), Some(&far));
        // No shorter path exists: the breadth-first distance agrees.
        let mut depth = 0;
        loop {
            let (near, _) = e.near(s, depth, &|_| true);
            if near[far] {
                break;
            }
            depth += 1;
        }
        assert_eq!(path.len(), depth + 1);
        let text = e.path_text();
        assert_eq!(text.lines().count(), path.len());
        assert!(text.starts_with(&format!("\t{s}")));
        assert!(e.state().contains("&to="));
        e.key(key::ESCAPE, false);
        assert!(e.path.is_empty() && e.selected() == Some(s));
    }

    #[test]
    fn the_keyboard_moves_the_view_and_walks_from_page_to_neighbour() {
        let mut e = explorer(800, 2400);
        let before = e.camera();
        e.key(key::RIGHT, false);
        assert!(e.camera().x > before.x);
        e.key(key::IN, false);
        assert!(e.camera().zoom > before.zoom);
        let s = e.order[0];
        e.select(Some(s), false);
        e.frame(0.0);
        let mut walked = 0;
        for k in [key::LEFT, key::RIGHT, key::UP, key::DOWN] {
            e.select(Some(s), false);
            if e.key(k, false) == act::DONE && e.selected() != Some(s) {
                let j = e.selected().unwrap();
                assert!(e.links_of(s).any(|l| e.other(l, s) == j));
                walked += 1;
            }
        }
        assert!(walked >= 2, "{walked}");
        assert_eq!(e.key(key::ENTER, false), act::OPEN);
        e.key(key::ESCAPE, false);
        assert_eq!(e.selected(), None);
    }

    #[test]
    fn the_address_keeps_the_view() {
        let mut e = explorer(800, 2400);
        let s = e.order[2];
        e.select(Some(s), false);
        e.set_depth(2);
        e.set_lens(Lens::Catalogue);
        e.show_kind(e.graph.tables.kind("paper").unwrap(), false);
        e.show_group(e.graph.tables.group("link").unwrap(), false);
        let state = e.state();
        assert_eq!(
            state,
            format!("at={}&lens=catalogue&depth=2&hide=paper&without=link", e.graph.slugs[s])
        );
        let mut other = explorer(800, 2400);
        other.restore(&format!("?{state}&nonsense=1"));
        assert_eq!(other.state(), state);
        assert_eq!(other.selected(), Some(s));
        other.restore("at=no-such-page");
        assert_eq!(other.selected(), Some(s));
    }

    #[test]
    fn a_page_is_found_by_its_name_or_by_the_search() {
        let mut e = explorer(800, 2400);
        e.graph.labels[7] = "Neural tangent kernel".to_string();
        e.graph.labels[8] = "The neural tangent kernel at infinite width".to_string();
        // A name that starts with what was typed comes before one that has it later.
        assert_eq!(e.find("neural tangent", &[], 8), [7, 8]);
        assert_eq!(e.find("Neural Tangent Kernel", &[], 8), [7, 8]);
        // The search of the site found pages by their addresses; those come first.
        let address = format!("wiki/{}/", e.graph.slugs[9]);
        assert_eq!(e.find("neural tangent", &[address, "wiki/elsewhere/".to_string()], 8), [9, 7, 8]);
        assert!(e.find("zzzz", &[], 8).is_empty());
        assert_eq!(e.find("Topic", &[], 1).len(), 1);
    }

    #[test]
    fn the_palette_names_the_stylesheet_s_colours() {
        let mut e = explorer(200, 400);
        let text = e.palette_text();
        assert!(text.starts_with("0\t--bg\n1\t--fg"));
        assert!(text.contains(&format!("{COLOURS}\tg-hub")) && text.contains(&format!("{GROUPS}\tgr-rests")));
        e.set_colour(INK, 0x123456);
        e.frame(0.0);
        assert_eq!(e.palette[INK], 0x123456);
    }
}
