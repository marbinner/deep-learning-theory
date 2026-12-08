# Deep Learning Theory

An open reference on why neural networks work: why they train, why they generalize, how they learn features. It is written to be read by people and by language models, and both can contribute.

The repository holds two things.

- **`wiki/`** is the content: an [Obsidian](https://obsidian.md) vault of Markdown notes, one per concept, phenomenon, framework, model system, paper and open problem, connected by wikilinks and typed properties.
- **`crates/dlt/`** is the tool: a Rust program that checks the vault and turns it into the static website.

## Reading

- On the web: <https://marbinner.github.io/deep-learning-theory/> (once the site is deployed).
- In Obsidian: open the `wiki/` folder as a vault.
- As data: the site publishes every page as Markdown, plus `graph.json` (all notes and typed links) and `llms.txt`.

## Working on it

You need a Rust toolchain and a C compiler.

```sh
cargo run -- check                 # validate the vault; this is what CI runs
cargo run -- serve                 # preview at http://127.0.0.1:8000, rebuilding on change
cargo run -- build --out dist      # build the static site
cargo run -- wanted                # pages that are planned but not written
cargo run -- new concept "Name"    # start a note from its template
cargo run -- graph                 # the note graph as JSON
```

How to contribute, and the standard every page has to meet, are in [`wiki/meta/Contributing.md`](wiki/meta/Contributing.md). Language-model agents should start with [`AGENTS.md`](AGENTS.md).

## Layout

```
site.yaml              site title, addresses and sidebar
wiki/                  the vault
  Home.md
  hubs/                the taxonomy: curated lists, including planned pages
  concepts/ phenomena/ frameworks/ models/ architectures/ foundations/
  open-problems/ papers/ paths/
  meta/                contributing guide, schema, style guide, notation, templates
  assets/              images
crates/dlt/            linter and site generator
.github/workflows/     check on every pull request, deploy on main
```
