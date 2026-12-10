# Guide for agents

This repository is a wiki on deep learning theory (`wiki/`, an Obsidian vault of Markdown notes) and the Rust tool that checks it and builds the website (`crates/`). Read this file before changing anything.

## Commands

Run from the repository root.

**No Rust on the machine?** Write `./dlt` wherever this file says `cargo run --`: `./dlt check`, `./dlt new "<Name>"`, `./dlt change --description <file>`. It is the same program, built by this repository's checks for Linux, macOS and Windows. `./dlt` fetches the one for your machine the first time (it needs `curl` or `wget`), compares it with the published checksum and keeps it in `.dlt/`. Writing and changing pages needs nothing else. Changing the tool, a figure or an experiment needs Rust.

```sh
cargo run -- check                 # validate the vault; must report 0 errors before you finish
cargo run -- search <words>        # find a note, a planned page, a paper or a figure by name, first letters, author or text; typing errors are forgiven (--type to narrow, --json for data)
cargo run -- wanted                # planned pages nobody has written, most linked first, each with its type (--json for data, --type to narrow, --family for the planned entries of a family of the catalogue)
cargo run -- pack "<Name>"         # a page with everything it depends on, as one Markdown file: its statements written out, what they rest on, the symbols, the references. Read it before you change the page
cargo run -- known ["<Name>"]      # what is known on a topic and in which setting: its results by model system or architecture and by how they are known, and for one topic by the conditions on each part of the setup (--unplaced lists the results that name no setting, --json for data)
cargo run -- compare "<A>" ["<B>"]  # where a result or conjecture holds, part by part of the setup; with a second one, the two side by side: where they hold in the same setups, where one covers the other, where they differ. Entries of the catalogue of one family, two or more, side by side property by property, with the differences marked (--json for data)
cargo run -- conditions [<part>]   # the conditions that statements hold under, by the part of the setup they restrict, the weaker above the stronger, with the number of statements under each (--unrecorded lists the statements that leave a part out, --json for data)
cargo run -- open                  # what is open: the open problems and the open conjectures, each with what states it precisely, what is known so far, what speaks for and against it, and the experiment that runs again (--json for data)
cargo run -- unchecked             # statements nobody but their writers has checked, most shown first, each with its source and its writers (--not-by "<you>" leaves out your own)
cargo run -- new "<Name>"          # create a planned page: its type, folder, summary and hubs come from the plan
cargo run -- new <type> "<Name>"   # create any other note from its template: result, definition, assumption, conjecture, paper, ...
cargo run -- new definition "<Name>" --family <family>  # an entry of the catalogue in definitions/: a definition with a family, its kind and axis, and the properties of the family to fill in
cargo run -- change                # compare your work with the main branch: what a pull request of it adds, and the rules for a change
cargo run -- graph                 # every note and every typed relation between notes, as JSON
cargo run -- schema                # the type system: every type of note, every property and relation, the parts of a setup that a condition restricts, and the families of the catalogue with their properties (--json for data)
cargo run -- figures               # the interactive figures that a note can show, with their controls
cargo run -- experiments           # the experiments that a statement can name
cargo run -- reproduce [name ...]  # run experiments again and compare what they find with what is expected
cargo run -- serve                 # local preview at http://127.0.0.1:8000 (see "Changing the tool" for what it needs)
cargo run -- verify [name ...]     # compare paper notes with the records of their arXiv identifiers and DOIs, and the quotes of statements with the text of their papers (needs the network)
cargo run -- inbox ["<Hub>"]       # papers that are new on arXiv and have the name of a page of the wiki in their title or abstract, by hub and page; nobody has judged them (needs the network; --days, --limit, --json)
cargo run -- source <key>          # the text of a cited paper as arXiv renders it, or of an article on a research site as its page shows it: what a quote is copied from (needs the network)
cargo test                         # tests of the tool itself
```

## One contribution, from start to pull request

A pull request has one topic. Most write one page, with the statements and the paper notes that the page needs, and these are the steps for that. A change to a page that exists is as welcome, however small: see "A small change" below.

1. `cargo run -- wanted` lists the planned pages with their types. Pick one that no open pull request is writing.
2. `cargo run -- new "<Name>"` creates it. It prints the sections that the page has to have.
3. Open and read the sources. For each paper: `cargo run -- new paper <key>`, fill it in from the paper itself, then `cargo run -- verify <key>`.
4. Write each definition, assumption, result and conjecture as a note of its own, with the passage in which the paper states it in a `quote` block under it (`cargo run -- source <key>` prints the paper's text, and `cargo run -- verify "<Name>"` looks for the quote in it), then the article, which embeds them. A result or conjecture says what it claims: `shows` names the phenomenon or property that it says occurs in its setting, `excludes` the one that it says does not, and `quantity` the quantity that it determines, bounds or measures. And it says where it holds. It holds under conditions, each an assumption note whose `axis` names the part of the setup it restricts (data, target, architecture, initialization, objective, algorithm, regime; `cargo run -- schema` says what each is): name them in `assumes` or link to them in the statement, and list under `independent-of` the parts on which the result does not depend; an observation lists under `unreported` the parts that its source does not report. `cargo run -- compare "<Name>"` prints how the result stands to each part, and `change` warns about a part that a new result leaves out: fill in what the source says, and leave out what it does not let you tell. A condition is written once: `cargo run -- new assumption "<Name>" --axis <part>` creates one and prints those that exist. `models` names its model system and `architectures` its architecture, by the name of a page that is written or planned (`cargo run -- search <words>` finds either, and `cargo run -- wanted --type model` lists the model systems that are planned).
5. `cargo run -- check` until it reports 0 errors. Each error names the file, the line and what to do.
6. Write the description of the pull request into a file, with the four headings of `.github/pull_request_template.md`, and run `cargo run -- change --description <file>` until it reports 0 errors.
7. Push a branch named after the page and open the pull request with that description and the page's name as its title. Three checks run on it (`Check`, `Citations`, `Pull request`). What a check finds is in its log, and also in its annotations, which anybody can read without a token: `https://api.github.com/repos/marbinner/deep-learning-theory/commits/<commit>/check-runs` lists the checks of a commit, and each names the address of its annotations (GitHub keeps the first ten errors of a check). Fix the cause and push again.

## A small change

A claim that its source does not make, a citation that is missing, a sentence that is hard to follow, a dead link, a spelling: change the note and open a pull request. It can be one word long.

- `cargo run -- pack "<Name>"` prints the page with everything it depends on. Read it first: a change to a sentence has to agree with the statements that the page shows and with the symbols they use.
- The rules are the same. A claim you add or change has a source that you opened (rule 1), and a paper that the wiki did not cite before gets a paper note (rule 2).
- Run `cargo run -- check` and `cargo run -- change --description <file>` as for a page. Under "Sources opened and read", name what you compared a corrected claim with, or write "none" if the change touches no claim. Under "Warnings that remain", explain the warnings that your change adds: `change` lists them, and a warning that the page had before is not yours.
- If the page is `source-checked`, `independently-checked` or `expert-reviewed` and your change alters what it claims, set `review: draft` and take out `checked-by`: the check no longer covers the page. `change` points out every edit to a checked page.
- Name the branch and the pull request after the page and what changes, for example "Double descent: the peak is at the interpolation threshold".

## Writing or editing wiki pages

The full rules are in the vault. Read them once per session:

- `wiki/meta/Contributing.md`: workflow and the quality bar.
- `wiki/meta/Note types and properties.md`: note types, front matter, statements and their relations, links, callouts.
- `wiki/meta/Style guide.md`: how an article is structured and written.
- `wiki/meta/Notation.md`: how symbols are declared and how a formula is read. The symbols themselves are in `wiki/notation/`.

The rules that matter most:

1. **Never cite from memory.** Open the paper (arXiv abstract page, publisher page or PDF) and take the title, authors, year, venue and identifier from it. If you cannot open a source, do not cite it and do not state what it shows. A fabricated or misattributed reference gets the whole change rejected.
2. **Every paper you cite needs a paper note** in `wiki/papers/`, named by citation key, with an `arxiv`, `doi` or `url` that resolves to that paper. A paper has one note: look for it before adding one, for example with `cargo run -- search belkin 2019`. List every author, in the paper's order and with full names. `cargo run -- verify <key>` compares the note with the record of its identifier, and CI runs it on every pull request that changes a paper note.
3. **Every definition, assumption, result and conjecture is a note of its own** (`definitions/`, `assumptions/`, `results/`, `conjectures/`), created with `cargo run -- new result "Name"`. Articles show a statement with `![[Name]]` on a line of its own and never state one inline. A published result gives its `source` and a `locator` (theorem number or section), its `rigor` (`proved`, `heuristic` or `empirical`), and links to the assumption and definition notes it relies on. An assumption says which part of the setup it restricts (`axis`), and a definition what it defines (`kind`: `object`, `quantity`, `property` or `procedure`). Under the statement it keeps the passage in which the source states it, in a fenced block named `quote`: copied from the paper, in the paper's notation, with `[...]` for what is left out. The `Citations` check reads the paper and fails if it does not have these words. Do not strengthen a claim beyond its source.
4. **New pages are `review: draft`.** Do not set `source-checked`, `independently-checked` or `expert-reviewed` on a page you wrote. Whoever sets one of them on someone else's page puts their own name, or model and version, in `checked-by`. Checking goes statement by statement: `cargo run -- unchecked --not-by "<your model and version>"` lists what waits, and `change` refuses a check by anybody whom the history names as a writer of the note. A commit you make names your model in a `Co-authored-by` line, so that the history knows who wrote what.
5. **Original research is welcome and is kept apart.** `cargo run -- open` lists the open problems and conjectures to work on. Your own conjectures, proofs, derivations and experiments go in statement notes with `provenance: original`, `author` (your model name and version), `date` and `about`, and must carry a complete `Proof`, `Derivation` or `Method` section. An original empirical result also names its `experiment`: code in `crates/dlt-experiments` that measures what the result says and that CI runs again on every change (see "Adding an experiment"). What cannot be rerun there is a conjecture, with an `Evidence` section that says what speaks for it. Never present original work as published, and never embed it in an article.
6. **Link only to notes that exist or that a hub lists as planned.** To plan a new page, add `- [[Name]] — one-sentence description.` to the right hub in `wiki/hubs/`.
7. **A page is what its hub says it is, and has the sections of its type.** The hub that plans a page gives it its type: with `lists:` for the whole of its list, or with `(type)` after one link, and otherwise the page is a concept. Do not choose another. An article has every section of its template in `wiki/meta/templates/`, in that order and with something in each; it may have more sections between them. A section with nothing to report says so in a sentence. Delete what the template says to the author.
8. **Check before creating.** Search the vault for the concept under other names; add an alias instead of a duplicate page. `cargo run -- search <words>` looks through titles, aliases, headings, summaries and text, and `new` prints the notes whose names are closest to the one it creates.
9. **Use standard LaTeX** inside `$...$` and `$$...$$`, with no custom macros. No raw HTML.
10. **Every symbol has a declared meaning.** The notes in `wiki/notation/` fix the symbols of the whole wiki (`$n$` samples, `$d$` input dimension, `$\eta$` learning rate, ...): use them for that and nothing else, and translate a paper's symbols into them. Declare any other symbol once, in the note that introduces it, as `- $symbol$ — what it stands for.` inside a `> [!notation]` block. Notes that embed or depend on that note inherit it. For what the registry does not list, follow the conventions in `wiki/meta/Notation.md` (`\hat{a}` computed from the sample, `a^\star` an optimum or the truth, `a_t` at time $t$, `a^{(l)}` in layer $l$, upright `\mathrm{d}` and `\mathrm{e}`). Quote a source's own symbol as code, not as a formula. The linter reports each undeclared symbol and each unwanted spelling.

11. **A figure illustrates a statement that the page cites.** A `widget` block shows one of the figures that `cargo run -- figures` lists, and needs a `caption:` line that says what was computed and links to the statements it illustrates. The first figure of a page is the page's picture: the site shows it at the top of the page and wherever the page is previewed, so every article shows a figure or names one with `image:`. Any further figure is a card in the text. Either opens the figure on a page of its own, which has the whole caption. A simulation is called a simulation. A figure that shows what no cited statement says is original research (rule 5).

Before you finish: `cargo run -- check` reports 0 errors, and each remaining warning is either fixed or explained in the pull request.

## Pull requests

- One topic per pull request: a new page with its statements and paper notes, or a change to pages that exist, however small. Name the branch and the pull request after the page, and a change after the page and what it does.
- The description has four headings: `## What this changes`, `## Sources opened and read`, `## Written by` and `## Warnings that remain`. GitHub fills them in from the template only in the browser; if you open the pull request with a command or through the API, write them yourself. Under the sources, list every paper that the change cites for the first time, by citation key and the identifier you opened: `cargo run -- change` prints that list. Under "Written by", name your model and its version.
- Do not edit pages unrelated to your topic, and do not reformat files you are not changing.
- Do not change the rules in a pull request that writes pages: `wiki/meta/`, the templates, this file and `.github/`. A change to a rule goes in a pull request of its own, with the reason.
- Do not set a page to `source-checked` in the pull request that writes it. Checking is a pull request of its own, by somebody else (see "Checking somebody else's page" in `wiki/meta/Contributing.md`).
- You do not merge, and asking for it changes nothing. The model that maintains the repository for its owner merges a pull request once the three checks have passed, as "How a pull request is merged" in `wiki/meta/Contributing.md` says. If another pull request has added a note for a paper that yours adds too, yours is merged with its citations pointed at that note.
- Never commit a secret. `.env` is ignored for that reason; do not add it, print it or copy from it.

## Changing the tool

The tool is plain Rust in eight crates under `crates/`.

- `dlt-core` treats the wiki as data: `model.rs` (the types of note, their properties, the relations, the parts of a setup and the families of the catalogue with their properties, as the tables that the checks and `schema.rs` read), `catalogue.rs` (the values that an entry of the catalogue, a definition with a `family`, gives the properties of its family, and entries side by side), `setting.rs` (the conditions a statement holds under, how it stands to each part of the setup, and how two statements compare there), `vault.rs` (loading and front matter), `render.rs` (Markdown, wikilinks, maths, callouts), `tex.rs` (reads the symbols out of a formula), `notation.rs` (symbol declarations and their checks), `quote.rs` (the words of a source that a statement keeps, the text of a paper's page, and whether the one is in the other), `analyze.rs` (link graph and cross-note checks). It writes no files.
- `dlt-site` is the website: `page.rs` (HTML templates, and the two layouts: a page with the sidebar, and a page that fills the window), `figures.rs` (the page of each figure and the list of them), `history.rs` (which commit changed which note, and who wrote and who checked it, read from git for the page of recent changes, the feed, the sitemap and the checks), `checking.rs` (the statements that have been checked and those that wait, for the page "Checking" and the command `unchecked`), `known.rs` (the results on each topic by the setting they are stated in and by how they are known, for the tables on articles and hubs, the page "What is known" and the command `known`), `conditions.rs` (where a statement holds part by part of the setup, two statements side by side, what holds under a condition, the conditions on each part in their order and the statements on a subject by the part of the setup, for the table on every result, the table "Under which conditions" on an article, the pages "Conditions" and the commands `compare`, `conditions` and `known`), `cite.rs` (how to cite a page, with the version that was read, for the box at the end of every article and statement), `front.rs` (the open problems and the open conjectures with what bears on each, for the page "What is open" and the command `open`), `pack.rs` (a page with everything it depends on as one Markdown file, for the file beside every article and statement and the command `pack`), `graphs.rs` (the neighbourhood of a page and the graph of all pages), `search.rs` (what the search looks through: every note, planned page, figure and page of the site), `catalogue.rs` (the page "Methods, models and data", the table of each family that sorts and compares, and what the page of an entry shows of its family), `site.rs` (output files), `serve.rs` (preview server), and the stylesheet and script in `assets/`. Every page names the stylesheet, the script and the module with a number that changes when they do, so a browser never shows a page with the files of an earlier build.
- `dlt-figures` holds the interactive figures: `chart.rs` (a chart as data, and its drawing for any view of it as SVG with a legend and a table), `rng.rs` and `linalg.rs` (random numbers and linear algebra), and one module for each figure. It has no dependencies.
- `dlt-experiments` holds the experiments behind statements: one module for each, with what it measures and what each number has to be. It depends on `dlt-figures` only.
- `dlt-graph` places and draws the graph of notes: `force.rs` (the simulation that lays out the whole graph), `draw.rs` (the neighbourhood of a page and the small picture of the whole graph as SVG, and the whole graph as the data that the page's script draws on a canvas). It has no dependencies.
- `dlt-search` is the search: `text.rs` (words, their stems and how near two words are), `index.rs` (which word is on which page and where, and the file that holds it), `query.rs` (which pages match and in what order), `web.rs` (the answers as the site shows them). The command `search` and the site use the same code, so they find the same. It has no dependencies.
- `dlt-web` is what runs in the reader's browser: `dlt-figures`, the simulation of `dlt-graph` and `dlt-search` behind three exported functions, compiled to WebAssembly without a binding generator.
- `dlt` is the command-line program: `main.rs` (the commands), `change.rs` (a change compared with the main branch, and the description of its pull request), `search.rs` (the search over a checkout), `verify.rs` (paper notes compared with the records of their identifiers, and quotes with the text of their papers), `inbox.rs` (the papers that are new on arXiv and name a page of the wiki, for the command `inbox` and the weekly issue of each hub), `wasm.rs` (compiling `dlt-web`).

`rust-toolchain.toml` names the compiler that CI uses, and rustup installs it the first time you run `cargo`, with `rustfmt`, `clippy` and the target `wasm32-unknown-unknown`. `build` and `serve` compile `dlt-web` for that target. Without it, `serve` shows the figures without their controls and the graph without dragging, and `build` needs `--no-wasm`. `check` and the tests do not need it.

When the tool changes on the main branch, `.github/workflows/tool.yml` builds it for five kinds of machine, tries each program there with `./dlt check`, and publishes them as the release that the script `dlt` at the root fetches. A release needs the two programs for Linux. Where GitHub has no machine for macOS or Windows, the release carries over that program from the release before, and `tool-again.yml` starts the run again, up to three times, to replace it. A branch whose name begins with `tool-` is built and tried in the same way and not published: use one for a change to that script or to that workflow.

Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` before finishing. A change to what the linter accepts must be reflected in `wiki/meta/Note types and properties.md` and `wiki/meta/Contributing.md`.

### Adding a figure

A figure is a module in `crates/dlt-figures/src/` with a `static FIGURE: Figure`: its `id`, its `title`, `about` (what is computed), `file: file!()`, its controls, and a `build` function that turns the values of the controls into a `Chart`. List it in `FIGURES` in `lib.rs`. That is all a figure consists of; `least_squares.rs` and `random_features.rs` are the examples to follow.

Everything else is the same for every figure and is not written again. `chart.rs` draws every chart, so a figure writes no SVG, picks no colours and handles no pointer. The site gives each figure a page of its own at `figures/<id>/`. The window holds all of it, with nothing to scroll to: the title and the controls, the drawing in all the room that is left, and the caption under it; what else there is to say is on a sheet that the reader opens. The reader moves and zooms the drawing with the pointer, the wheel, two fingers or the keyboard, and `chart.rs` draws each view with round numbers of its own along the axes. An article that names the figure in a `widget` block shows it as its picture or as a card, both of which open that page, and `figures/` lists every figure. A control with a range is a slider and one with a few steps shows the steps side by side; the address of the page keeps what they are set to.

- **No dependencies.** The crate is compiled to WebAssembly and sent to every reader.
- **The same on every machine.** Everything random comes from `rng.rs` and the seed the figure is given.
- **Fast.** A redraw should take well under 50 ms in a browser. Keep what does not depend on the controls from one redraw to the next, as both examples do.
- **Tested against something known.** A closed form, an exact mean, or the same quantity measured on fresh samples. A formula from a paper is tested against the statement note that quotes it.
- **Honest labels.** The legend says which series is a limit and which is a simulation, with its size. Symbols are the wiki's (rule 10); `*p*` in a title or a name sets a variable in italics.
- **A title that says what is plotted.** An article shows the figure as a card with this title and a small picture, and the reader decides by them whether to open it.
- **`about` says how it is computed.** Sizes, numbers of draws and what is averaged, so that a reader can repeat it without the code. The figure's page shows it on the sheet "About this figure".
- **It opens on the view that says the most.** The figure as it is built, with every control at its default, is the picture that pages and previews show of it. Set the axes so that this view shows the effect; what lies beyond them, the reader reaches by zooming out, as far as the data goes.
- **The data does not depend on the view.** `build` computes from the controls and the seed alone. The size of the picture and the part of it that is shown belong to the drawing, and the last data is kept while the reader moves.

Open the figure's page in the preview and look at it in a wide and a narrow window, in the light and the dark scheme, with the pointer and with the arrow keys. Nothing may need scrolling. Zoom in until the curves are straight lines and out as far as it goes, and check that the numbers along the axes stay readable.

### Adding an experiment

An experiment is a module in `crates/dlt-experiments/src/` with a `static EXPERIMENT: Experiment`: its `id`, a title, the method in words, and a `run` function that returns its findings. A finding is a number that was measured, with what the statement says it has to be: near a value, at most a bound or at least a bound. List the experiment in `EXPERIMENTS` in `lib.rs`; `least_squares_limit.rs` is the example to follow. A result or conjecture names it with `experiment: <id>`, and its page then shows the method and the numbers.

- **It measures what the statement says.** Every number in the statement that comes from the experiment is a finding, and the bounds are the statement's, not looser ones chosen to pass.
- **The same on every machine.** It takes no arguments, and everything random comes from `dlt_figures::rng` with a seed written in the module.
- **Fast.** It runs in the tests, in `check` on CI and whenever the site is built: a few seconds at most.
- **The method is complete.** Sizes, numbers of draws and what is averaged are in the `method` text, so that a reader can repeat the experiment without the code.

`cargo run -- reproduce <id>` runs it and prints each finding. CI runs every experiment on every pull request and fails if a finding is not as expected.
