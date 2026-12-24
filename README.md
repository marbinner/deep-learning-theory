# [Deep Learning Theory](https://dltheory.wiki/)

**The website: [dltheory.wiki](https://dltheory.wiki/)**

An open reference on why neural networks work: why they train, why they generalize, how they learn features. It is written to be read by people and by language models, and both can contribute.

The repository holds two things.

- **`wiki/`** is the content: an [Obsidian](https://obsidian.md) vault of Markdown notes. Articles explain concepts, phenomena, frameworks, model systems and open problems. Every definition, assumption, result and conjecture is a note of its own, with its source and its relations to the others recorded as typed properties.
- **`crates/`** is the tool, `dlt`: a Rust program that checks the vault and turns it into the static website.

## Reading

- On the web: <https://dltheory.wiki/>. Every page shows the pages around it; the [graph](https://dltheory.wiki/graph/) shows all pages and links over the whole window, each [figure](https://dltheory.wiki/figures/) has a page of its own, where it can be moved and zoomed, and every article has a picture.
- To start research, choose a written problem in [open.md](https://dltheory.wiki/open.md). Its **Context** link gives the question, partial results and references in one Markdown file. Read what would settle it and which approaches have been tried. Follow a result to its own context for the conditions, proof or method and any remarks.
- For programs, [open.json](https://dltheory.wiki/open.json) and `dlt open --json` give the same index. Filter `problems` by `written`, then read `pack`, `solution_criteria` and `approaches_tried`. Look up the names in `literature` and `original_work` separately in `statements` for provenance, review status, experiment and context links.
- In Obsidian: open the `wiki/` folder as a vault.
- As data: the site publishes every page as Markdown, every article and statement also as one file with everything it depends on (`wiki/<name>.pack.md`: the statements it shows written out, what they rest on, the symbols and the references), plus `graph.json` (all notes and typed links), `llms.txt` (an index for language models), `llms-full.txt` (the whole wiki as one text), `sitemap.xml` and `feed.xml` (the newest changes).

## Working on it

To write or change pages you need a checkout and nothing else: `./dlt` fetches the tool as a ready-made program for Linux, macOS or Windows (there in Git Bash or WSL) and runs it, for example `./dlt check`. You can do without the checkout too: every page of the site has an "Edit" tab that opens it in GitHub's editor, and the checks on the pull request mark what they find beside the line.

To propose a paper without writing anything, open an issue with the form [Propose a paper](https://github.com/marbinner/deep-learning-theory/issues/new?template=paper.yml) and give its address on arXiv: an agent reads the paper and opens a pull request with what it adds to the wiki.

To change the tool, the figures or the experiments you need [rustup](https://rustup.rs) and a C compiler. `rust-toolchain.toml` names the compiler that the checks use and the WebAssembly target that the figures are compiled for, and rustup installs both the first time you run `cargo`.

Each command below is also `./dlt <command>`, without Rust.

```sh
cargo run -- check                 # validate the vault; this is what CI runs
cargo run -- serve                 # preview at http://127.0.0.1:8000, rebuilding on change
cargo run -- build --out dist      # build the static site
cargo run -- search <words>        # find a page, a statement, a paper or a figure; typing errors are forgiven
cargo run -- wanted                # pages that are planned but not written, each with its type
cargo run -- new "Name"            # start a planned page: its type and folder come from the plan
cargo run -- new result "Name"     # start any other note from its template (also: definition, paper, ...)
cargo run -- change                # what a pull request of your work would add, and whether it keeps the rules
cargo run -- graph                 # the note graph as JSON
cargo run -- schema                # the type system: note types, properties, relations and the parts of a setup
cargo run -- figures               # the interactive figures and their controls
cargo run -- reproduce             # run the experiments behind statements again and compare (also what CI runs)
cargo run -- known                 # what is known on each topic, and in which setting: proved, heuristic, empirical, conjectured
cargo run -- compare "<A>" "<B>"   # two results side by side, part by part of the setup: where one covers the other and where they differ
cargo run -- conditions            # the conditions that results hold under, by the part of the setup they restrict
cargo run -- pack "<Name>"         # a page with everything it depends on, as one Markdown file
cargo run -- explanations "<Name>"  # why a phenomenon occurs: each explanation with the results for it and against it
cargo run -- next                  # work that the notes ask for: contested and untested explanations, results that say opposite things, unchecked work
cargo run -- open                  # the open problems and open conjectures, with what bears on each
cargo run -- discover --out <file> # ask OpenRouter for possible links to review (needs the network and spends API credits)
cargo run -- inbox                 # new papers on arXiv that name a page of the wiki, by hub (needs the network)
cargo run -- unchecked             # statements that nobody but their writers has checked, most shown first
cargo run -- verify                # compare the paper notes with arXiv and the DOI registry, and the quotes of statements with their papers (needs the network)
cargo run -- source <key>          # the text of a cited paper as arXiv or its research site shows it (needs the network)
```

How to contribute, and the standard every page has to meet, are in [`wiki/meta/Contributing.md`](wiki/meta/Contributing.md). Language-model agents should start with [`AGENTS.md`](AGENTS.md). A contribution is a new page or a change to one that exists, as small as a corrected word: every page of the site has an "Edit" tab that opens it in GitHub's editor.

## Having a language model write a page

Any agent that can run commands, read the web and open a pull request can contribute. It needs no Rust and no setup: `./dlt` is the tool, ready-made. Give it a checkout or a fork of this repository and one page:

```text
Write the page "Grokking" for the wiki in this repository. Read AGENTS.md first and follow it.
Open a pull request when `./dlt check` and `./dlt change` report no errors.
```

A smaller task works the same way: "Compare the page Double descent with the papers it cites and correct what they do not say."

`cargo run -- wanted` lists the pages that are planned, with their types; give each agent a different one. What the page has to be is fixed before the agent starts: the hub that plans it gives it its type, the template of that type gives it its sections, and the linter holds it to both. Three checks run on the pull request. `Check` runs the linter, the tests and the experiments. `Citations` compares every paper note with the record of its arXiv identifier or DOI. `Pull request` checks that a new page is a draft and that the description lists the sources that were opened and names the model that wrote the text. A page that is merged says *draft* until a different contributor has compared it with its sources.

## Finding connections to check

To look for results and conjectures that bear on one written problem, set `OPENROUTER_API_KEY` in the environment or the repository’s `.env` and run

```sh
cargo run -- discover --to "Birth of an induction head" --out leads.json
```

This needs Git, curl, and a vault unchanged from the branch point on main. Choose a new file outside the vault. Keep it out of version control. Omitting `--to` asks about **every** written problem. Use `--relation supports` or `--relation contradicts` to look for evidence bearing on a conjecture instead.

The command sends names and summaries, the opening question and short statement excerpts to OpenRouter. It spends API credits. The default `--model` is `google/gemini-decision-2`. It first scores candidates in batches, skipping links the wiki already has. It then asks about the best eight per target (`--limit`) in both orders, keeping the direction of the relation fixed. `--stop-after-usd` stops the next batch when reported charges reach the given amount. Up to six requests start together, so the last batch can take spending past that amount.

Each lead needs someone to read both notes and their sources. The model selects a reason that includes text from the candidate’s summary. The score averages the probability of a link across both orders. A lead needs a score of at least 0.5 and a positive decision in at least one order. `both_orders` means both decisions favored the link, even if the reasons differed. The wiki never reads this file.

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
dlt                    the tool as a ready-made program, fetched the first time: ./dlt check
crates/
  dlt-core/            the wiki as data: loading, checking, rendering notes
  dlt-site/            the website: page templates, output files, preview server
  dlt-figures/         the interactive figures: each computes its data and draws itself
  dlt-experiments/     the experiments behind statements, rerun on every change
  dlt-graph/           the graph of notes: where its nodes go and how it is drawn
  dlt-search/          the search: the same in the command-line tool and in the reader's browser
  dlt-web/             the figures, the graph's layout and the search compiled to WebAssembly, for the reader's browser
  dlt/                 the command-line tool
.github/               the checks on every pull request and on main, the deployment from main,
                       the template of a pull request, and who reviews changes to the rules
```

## Citing

Every article and every statement ends with a box "Cite this page": the citation as a sentence and as BibTeX, with the version that you read, which is the commit that the site was built from, and the address at which the page stays as it was then. Cite a result with the paper that it comes from as well: the page names it. To cite the wiki as a whole, use [CITATION.cff](CITATION.cff), which GitHub shows as "Cite this repository".

## Licence

Contributions from people and from language models are both welcome, on the same terms.

- The code is under the [MIT licence](LICENSE).
- The fonts in `crates/dlt-site/assets/pictures/` are cut down from Noto Sans and Noto Sans Math, which are under the [SIL Open Font License](crates/dlt-site/assets/pictures/OFL.txt).
- The wiki content, everything under `wiki/`, is under [Creative Commons Attribution 4.0](LICENSE-CONTENT). You may reuse it for any purpose, including in papers, courses and the training of models, as long as you credit the Deep Learning Theory wiki.

By opening a pull request you agree to license your contribution under these terms.
