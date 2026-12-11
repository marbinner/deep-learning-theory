//! The graph of all pages as the site hands it to the reader's browser: one binary file with
//! the numbers, which the module reads as it is, and one text file with the names.
//!
//! The binary file is little-endian. It starts with `DLTG`, the version, the number of nodes
//! `n`, of links `m` and of communities `c`, and a word that is zero; then, each part after
//! the other and without gaps:
//!
//! - the place of each node, as two `f32`;
//! - the two ends of each link, as two `u32`: the node that declares the relation first;
//! - the community of each node, as a `u32`;
//! - the node that names each community, as a `u32`;
//! - the type of each node, as a byte: its place in the table of types;
//! - the family of each node in the catalogue, as a byte: its place in the table of families
//!   plus one, or zero for a node that is no entry of the catalogue;
//! - what else is known of each node, as a byte of flags ([`OPEN`]);
//! - the relation of each link, as a byte: its place in the table of relations.
//!
//! The text file has a line `dlt-graph 1`, and then four tables and the nodes, each under a
//! line with its name and its length: `kinds` (key, name, and the family of colour), `groups`
//! (key and name), `relations` (key, name, name of the other direction, and the place of its
//! group), `families` (key and name), and `nodes` (the address of the page within the wiki
//! and its name). Fields are separated by tabs.

/// The flag of a node that is an open problem, or a conjecture that is open.
pub const OPEN: u8 = 1;

const MAGIC: &[u8; 4] = b"DLTG";
const VERSION: u32 = 1;
const HEAD: &str = "dlt-graph 1";

/// A type of note.
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub key: String,
    pub label: String,
    /// The family that decides its colour, as the stylesheet names it: `article`, `statement`,
    /// `paper` or `hub`.
    pub colour: String,
}

/// A group of relations, which share a colour and are shown or left out together.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub key: String,
    pub label: String,
}

/// A typed relation, or the plain link.
#[derive(Clone, Debug, PartialEq)]
pub struct Relation {
    pub key: String,
    /// Its name from the note that declares it: "Assumes".
    pub label: String,
    /// Its name from the note it points to: "Assumed by". Empty where that direction has no
    /// name of its own.
    pub inverse: String,
    /// Its place among the groups.
    pub group: usize,
}

/// A family of the catalogue.
#[derive(Clone, Debug, PartialEq)]
pub struct Family {
    pub key: String,
    pub label: String,
}

/// What the numbers of the binary file stand for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tables {
    pub kinds: Vec<Kind>,
    pub groups: Vec<Group>,
    pub relations: Vec<Relation>,
    pub families: Vec<Family>,
}

impl Tables {
    /// The place of the type with this key.
    pub fn kind(&self, key: &str) -> Option<usize> {
        self.kinds.iter().position(|kind| kind.key == key)
    }

    /// The place of the relation with this key.
    pub fn relation(&self, key: &str) -> Option<usize> {
        self.relations.iter().position(|relation| relation.key == key)
    }

    /// The place of the group with this key.
    pub fn group(&self, key: &str) -> Option<usize> {
        self.groups.iter().position(|group| group.key == key)
    }
}

/// The graph of all pages, laid out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    pub tables: Tables,
    pub at: Vec<(f32, f32)>,
    pub ends: Vec<(u32, u32)>,
    pub community: Vec<u32>,
    pub heads: Vec<u32>,
    pub kind: Vec<u8>,
    pub family: Vec<u8>,
    pub flags: Vec<u8>,
    pub relation: Vec<u8>,
    /// The address of each page within the wiki: `wiki/<slug>/` for a slug, the front page
    /// for none.
    pub slugs: Vec<String>,
    pub labels: Vec<String>,
}

/// A text on one line and without tabs.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Graph {
    pub fn nodes(&self) -> usize {
        self.at.len()
    }

    pub fn links(&self) -> usize {
        self.ends.len()
    }

    pub fn communities(&self) -> usize {
        self.heads.len()
    }

    /// The binary file.
    pub fn to_bytes(&self) -> Vec<u8> {
        let (n, m, c) = (self.nodes(), self.links(), self.communities());
        let mut out = Vec::with_capacity(24 + 15 * n + 9 * m + 4 * c);
        out.extend_from_slice(MAGIC);
        for word in [VERSION, n as u32, m as u32, c as u32, 0] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        for &(x, y) in &self.at {
            out.extend_from_slice(&x.to_le_bytes());
            out.extend_from_slice(&y.to_le_bytes());
        }
        for &(a, b) in &self.ends {
            out.extend_from_slice(&a.to_le_bytes());
            out.extend_from_slice(&b.to_le_bytes());
        }
        for &word in self.community.iter().chain(&self.heads) {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out.extend_from_slice(&self.kind);
        out.extend_from_slice(&self.family);
        out.extend_from_slice(&self.flags);
        out.extend_from_slice(&self.relation);
        out
    }

    /// The text file.
    pub fn names(&self) -> String {
        let mut out = String::with_capacity(48 * self.nodes() + 4096);
        out.push_str(HEAD);
        out.push('\n');
        let mut table = |name: &str, rows: Vec<Vec<String>>| {
            out.push_str(&format!("{name}\t{}\n", rows.len()));
            for row in rows {
                let fields: Vec<String> = row.iter().map(|field| flat(field)).collect();
                out.push_str(&fields.join("\t"));
                out.push('\n');
            }
        };
        let t = &self.tables;
        table(
            "kinds",
            t.kinds
                .iter()
                .map(|k| vec![k.key.clone(), k.label.clone(), k.colour.clone()])
                .collect(),
        );
        table("groups", t.groups.iter().map(|g| vec![g.key.clone(), g.label.clone()]).collect());
        table(
            "relations",
            t.relations
                .iter()
                .map(|r| vec![r.key.clone(), r.label.clone(), r.inverse.clone(), r.group.to_string()])
                .collect(),
        );
        table(
            "families",
            t.families.iter().map(|f| vec![f.key.clone(), f.label.clone()]).collect(),
        );
        table(
            "nodes",
            self.slugs
                .iter()
                .zip(&self.labels)
                .map(|(slug, label)| vec![slug.clone(), label.clone()])
                .collect(),
        );
        out
    }

    /// The graph from its two files, checked: every number stands for something that exists.
    pub fn read(bytes: &[u8], names: &str) -> Result<Graph, String> {
        if bytes.len() < 24 || &bytes[..4] != MAGIC {
            return Err("the data of the graph does not start as it should".to_string());
        }
        let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        if word(4) != VERSION {
            return Err(format!("the data of the graph has version {}, not {VERSION}", word(4)));
        }
        let (n, m, c) = (word(8) as usize, word(12) as usize, word(16) as usize);
        if bytes.len() != 24 + 15 * n + 9 * m + 4 * c {
            return Err(format!(
                "the data of the graph has {} bytes, which is not right for its {n} nodes and {m} links",
                bytes.len()
            ));
        }
        // The parts in their order; each is read where the one before ended.
        let mut place = 24;
        let mut take = |count: usize| {
            let part = &bytes[place..place + count];
            place += count;
            part
        };
        let float = |part: &[u8], k: usize| f32::from_le_bytes([part[4 * k], part[4 * k + 1], part[4 * k + 2], part[4 * k + 3]]);
        let int = |part: &[u8], k: usize| u32::from_le_bytes([part[4 * k], part[4 * k + 1], part[4 * k + 2], part[4 * k + 3]]);
        let places = take(8 * n);
        let at: Vec<(f32, f32)> = (0..n).map(|i| (float(places, 2 * i), float(places, 2 * i + 1))).collect();
        let pairs = take(8 * m);
        let ends: Vec<(u32, u32)> = (0..m).map(|k| (int(pairs, 2 * k), int(pairs, 2 * k + 1))).collect();
        let part = take(4 * n);
        let community: Vec<u32> = (0..n).map(|i| int(part, i)).collect();
        let part = take(4 * c);
        let heads: Vec<u32> = (0..c).map(|k| int(part, k)).collect();
        let kind = take(n).to_vec();
        let family = take(n).to_vec();
        let flags = take(n).to_vec();
        let relation = take(m).to_vec();

        let (tables, slugs, labels) = read_names(names)?;
        if slugs.len() != n {
            return Err(format!("the names of the graph are for {} nodes, and it has {n}", slugs.len()));
        }
        let graph = Graph {
            tables,
            at,
            ends,
            community,
            heads,
            kind,
            family,
            flags,
            relation,
            slugs,
            labels,
        };
        graph.check()?;
        Ok(graph)
    }

    /// Whether every number stands for something that exists.
    fn check(&self) -> Result<(), String> {
        let (n, c) = (self.nodes() as u32, self.communities() as u32);
        let t = &self.tables;
        if self.at.iter().any(|&(x, y)| !x.is_finite() || !y.is_finite()) {
            return Err("a place in the graph is not a number".to_string());
        }
        if self.ends.iter().any(|&(a, b)| a >= n || b >= n) {
            return Err("a link of the graph ends at a node that does not exist".to_string());
        }
        if self.community.iter().any(|&k| k >= c) || self.heads.iter().any(|&h| h >= n) {
            return Err("a community of the graph does not exist".to_string());
        }
        if self.kind.iter().any(|&k| usize::from(k) >= t.kinds.len())
            || self.family.iter().any(|&f| usize::from(f) > t.families.len())
            || self.relation.iter().any(|&r| usize::from(r) >= t.relations.len())
            || t.relations.iter().any(|r| r.group >= t.groups.len())
        {
            return Err("a type, family or relation of the graph is not in its tables".to_string());
        }
        Ok(())
    }
}

type Named = (Tables, Vec<String>, Vec<String>);

fn read_names(text: &str) -> Result<Named, String> {
    let mut lines = text.lines();
    if lines.next() != Some(HEAD) {
        return Err(format!("the names of the graph do not start with `{HEAD}`"));
    }
    let mut table = |name: &str, width: usize| -> Result<Vec<Vec<String>>, String> {
        let head = lines.next().unwrap_or("");
        let count: usize = head
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('\t'))
            .and_then(|count| count.parse().ok())
            .ok_or_else(|| format!("expected the table `{name}` in the names of the graph, found `{head}`"))?;
        (0..count)
            .map(|_| {
                let line = lines.next().ok_or_else(|| format!("the table `{name}` ends early"))?;
                let fields: Vec<String> = line.split('\t').map(str::to_string).collect();
                if fields.len() != width {
                    return Err(format!("a line of the table `{name}` has {} fields, not {width}", fields.len()));
                }
                Ok(fields)
            })
            .collect()
    };
    let kinds = table("kinds", 3)?
        .into_iter()
        .map(|f| Kind {
            key: f[0].clone(),
            label: f[1].clone(),
            colour: f[2].clone(),
        })
        .collect();
    let groups = table("groups", 2)?
        .into_iter()
        .map(|f| Group {
            key: f[0].clone(),
            label: f[1].clone(),
        })
        .collect();
    let relations = table("relations", 4)?
        .into_iter()
        .map(|f| {
            Ok(Relation {
                key: f[0].clone(),
                label: f[1].clone(),
                inverse: f[2].clone(),
                group: f[3].parse().map_err(|_| format!("`{}` is not the place of a group", f[3]))?,
            })
        })
        .collect::<Result<_, String>>()?;
    let families = table("families", 2)?
        .into_iter()
        .map(|f| Family {
            key: f[0].clone(),
            label: f[1].clone(),
        })
        .collect();
    let nodes = table("nodes", 2)?;
    let (slugs, labels) = nodes
        .into_iter()
        .map(|mut f| (std::mem::take(&mut f[0]), std::mem::take(&mut f[1])))
        .unzip();
    Ok((
        Tables {
            kinds,
            groups,
            relations,
            families,
        },
        slugs,
        labels,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn small() -> Graph {
        Graph {
            tables: crate::synthetic::tables(),
            at: vec![(0.0, 0.0), (95.0, -3.5), (40.0, 80.25)],
            ends: vec![(1, 0), (2, 0)],
            community: vec![0, 0, 1],
            heads: vec![0, 2],
            kind: vec![0, 2, 3],
            family: vec![0, 1, 0],
            flags: vec![0, 0, OPEN],
            relation: vec![0, 3],
            slugs: vec!["topic".into(), "main-theorem".into(), "smith2020".into()],
            labels: vec!["Topic".into(), "Main\ttheorem".into(), "Smith 2020".into()],
        }
    }

    #[test]
    fn the_graph_is_written_and_read_back() {
        let graph = small();
        let bytes = graph.to_bytes();
        assert_eq!(&bytes[..4], b"DLTG");
        assert_eq!(bytes.len(), 24 + 15 * 3 + 9 * 2 + 4 * 2);
        let names = graph.names();
        assert!(names.starts_with("dlt-graph 1\nkinds\t"));
        // A tab in a name would end its field; it is a space in the file.
        assert!(
            names.ends_with("nodes\t3\ntopic\tTopic\nmain-theorem\tMain theorem\nsmith2020\tSmith 2020\n"),
            "{names}"
        );
        let back = Graph::read(&bytes, &names).unwrap();
        assert_eq!(back.labels[1], "Main theorem");
        assert_eq!(
            Graph {
                labels: graph.labels.clone(),
                ..back.clone()
            },
            graph
        );
        assert_eq!(back.to_bytes(), bytes);
    }

    #[test]
    fn data_that_does_not_fit_is_refused() {
        let graph = small();
        let (bytes, names) = (graph.to_bytes(), graph.names());
        assert!(Graph::read(&bytes[..bytes.len() - 1], &names).unwrap_err().contains("bytes"));
        assert!(Graph::read(b"PNG.", &names).is_err());
        assert!(Graph::read(&bytes, "dlt-graph 2\n").unwrap_err().contains("start with"));
        assert!(Graph::read(&bytes, &names.replace("nodes\t3", "nodes\t2")).is_err());
        let mut far = graph.clone();
        far.ends[0] = (1, 9);
        assert!(Graph::read(&far.to_bytes(), &names).unwrap_err().contains("does not exist"));
        let mut odd = graph.clone();
        odd.relation[1] = 200;
        assert!(Graph::read(&odd.to_bytes(), &names).unwrap_err().contains("tables"));
        let mut lost = graph;
        lost.at[0].0 = f32::NAN;
        assert!(Graph::read(&lost.to_bytes(), &names).unwrap_err().contains("not a number"));
    }
}
