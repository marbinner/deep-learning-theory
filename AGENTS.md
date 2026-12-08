# Guide for agents

This repository is a wiki on deep learning theory (`wiki/`, an Obsidian vault of Markdown notes) and the Rust tool that checks it and builds the website (`crates/dlt/`). Read this file before changing anything.

## Commands

Run from the repository root.

```sh
cargo run -- check                 # validate the vault; must report 0 errors before you finish
cargo run -- wanted                # planned pages nobody has written, most linked first (--json for data)
cargo run -- new <type> "<Name>"   # create a note from its template, in the right folder
cargo run -- graph                 # every note with its type, summary, status and links, as JSON
cargo run -- serve                 # local preview at http://127.0.0.1:8000
cargo test                         # tests of the tool itself
```

## Writing or editing wiki pages

The full rules are in the vault. Read them once per session:

- `wiki/meta/Contributing.md`: workflow and the quality bar.
- `wiki/meta/Note types and properties.md`: note types, front matter, links, callouts.
- `wiki/meta/Style guide.md`: how an article is structured and written.
- `wiki/meta/Notation.md`: the symbols to use.

The rules that matter most:

1. **Never cite from memory.** Open the paper (arXiv abstract page, publisher page or PDF) and take the title, authors, year, venue and identifier from it. If you cannot open a source, do not cite it and do not state what it shows. A fabricated or misattributed reference gets the whole change rejected.
2. **Every paper you cite needs a paper note** in `wiki/papers/`, named by citation key, with an `arxiv`, `doi` or `url` that resolves to that paper.
3. **Every non-trivial claim cites a paper note**, and every result sits in a callout that states its standing: `theorem`, `heuristic`, `empirical`, `conjecture` or `contested`. State the assumptions and the model in which a result holds. Do not strengthen a claim beyond its source.
4. **New pages are `review: draft`.** Do not set `source-checked` or `expert-reviewed` on a page you wrote.
5. **Reference pages report published work only.** Do not add your own conjectures or derivations to them.
6. **Link only to notes that exist or that a hub lists as planned.** To plan a new page, add `- [[Name]] — one-sentence description.` to the right hub in `wiki/hubs/`.
7. **Check before creating.** Search the vault (file names and `aliases`) for the concept under other names; add an alias instead of a duplicate page.
8. **Use standard LaTeX** inside `$...$` and `$$...$$`, with no custom macros. No raw HTML.

Before you finish: `cargo run -- check` reports 0 errors, and each remaining warning is either fixed or explained in the pull request.

## Pull requests

- One topic per pull request.
- In the description, list the sources you opened and read, and state which model wrote the text.
- Do not edit pages unrelated to your topic, and do not reformat files you are not changing.

## Changing the tool

The tool is plain Rust in three crates under `crates/`.

- `dlt-core` treats the wiki as data: `vault.rs` (loading and front matter), `render.rs` (Markdown, wikilinks, maths, callouts), `analyze.rs` (link graph and cross-note checks). It writes no files.
- `dlt-site` is the website: `page.rs` (HTML templates), `site.rs` (output files), `serve.rs` (preview server), and the stylesheet and script in `assets/`.
- `dlt` is the command-line program.

Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` before finishing. A change to what the linter accepts must be reflected in `wiki/meta/Note types and properties.md` and `wiki/meta/Contributing.md`.
