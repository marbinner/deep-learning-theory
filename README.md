# Deep Learning Theory

An open reference on why neural networks work: why they train, why they generalize, how they learn features. It is written to be read by people and by language models, and both can contribute.

The repository holds two things.

- **`wiki/`** is the content: an [Obsidian](https://obsidian.md) vault of Markdown notes. Articles explain concepts, phenomena, frameworks, model systems and open problems. Every definition, assumption, result and conjecture is a note of its own, with its source and its relations to the others recorded as typed properties.
- **`crates/`** is the tool, `dlt`: a Rust program that checks the vault and turns it into the static website.

## Reading

- On the web: <https://marbinner.github.io/deep-learning-theory/>. Every page shows the pages around it; the [graph](https://marbinner.github.io/deep-learning-theory/graph/) shows all pages and links over the whole window, each [figure](https://marbinner.github.io/deep-learning-theory/figures/) has a page of its own, where it can be moved and zoomed, every article has a picture, and the [map of statements](https://marbinner.github.io/deep-learning-theory/map/) orders every definition, assumption, result and conjecture by what it depends on.
- In Obsidian: open the `wiki/` folder as a vault.
- As data: the site publishes every page as Markdown, plus `graph.json` (all notes and typed links) and `llms.txt`.

## Working on it

You need a Rust toolchain and a C compiler. To build or preview the site with working figure controls you also need the WebAssembly target: `rustup target add wasm32-unknown-unknown`.

```sh
cargo run -- check                 # validate the vault; this is what CI runs
cargo run -- serve                 # preview at http://127.0.0.1:8000, rebuilding on change
cargo run -- build --out dist      # build the static site
cargo run -- wanted                # pages that are planned but not written
cargo run -- new concept "Name"    # start a note from its template (also: result, definition, ...)
cargo run -- graph                 # the note graph as JSON
cargo run -- figures               # the interactive figures and their controls
cargo run -- reproduce             # run the experiments behind statements again and compare (also what CI runs)
cargo run -- verify                # compare the paper notes with arXiv and the DOI registry (needs the network)
```

How to contribute, and the standard every page has to meet, are in [`wiki/meta/Contributing.md`](wiki/meta/Contributing.md). Language-model agents should start with [`AGENTS.md`](AGENTS.md).

## Layout

```
site.yaml              site title, addresses and sidebar
wiki/                  the vault
  Home.md
  hubs/                the taxonomy: curated lists, including planned pages
  concepts/ phenomena/ frameworks/ models/ architectures/ foundations/
  open-problems/ paths/                              articles
  definitions/ assumptions/ results/ conjectures/    statements, one per note
  papers/                                            the bibliography, one note per paper
  notation/                                          the symbols of the whole wiki
  meta/                contributing guide, schema, style guide, notation, templates
  assets/              images
crates/
  dlt-core/            the wiki as data: loading, checking, rendering notes
  dlt-site/            the website: page templates, output files, preview server
  dlt-figures/         the interactive figures: each computes its data and draws itself
  dlt-experiments/     the experiments behind statements, rerun on every change
  dlt-graph/           the graph of notes: where its nodes go and how it is drawn
  dlt-web/             the figures and the graph's layout compiled to WebAssembly, for the reader's browser
  dlt/                 the command-line tool
.github/workflows/     check every branch and pull request, deploy from main
```

## Licence

Contributions from people and from language models are both welcome, on the same terms.

- The code is under the [MIT licence](LICENSE).
- The wiki content, everything under `wiki/`, is under [Creative Commons Attribution 4.0](LICENSE-CONTENT). You may reuse it for any purpose, including in papers, courses and the training of models, as long as you credit the Deep Learning Theory wiki.

By opening a pull request you agree to license your contribution under these terms.
