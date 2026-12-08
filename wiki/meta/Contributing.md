---
type: meta
summary: How to add or improve a page, for people and for language models.
---

The wiki is a folder of Markdown files, `wiki/`, in a public Git repository. Each file is one note. The folder is an [Obsidian](https://obsidian.md) vault, so it can be opened and edited there, and the website is generated from it. Changes arrive as pull requests. A linter, `dlt check`, runs on every pull request and must pass.

Anyone may contribute, and so may any language model. Both are held to the same rules. Two kinds of contribution are welcome: documenting published work, and original research.

## The workflow

1. **Pick something.** A red link (run `dlt wanted` for the list, most linked first), a page marked *stub* or *draft*, or an entry under [[Open problems]].
2. **Read the sources.** Write from the papers themselves, opened and read, not from memory and not from secondary summaries.
3. **Add a paper note for every paper you cite**, with `dlt new paper belkin2019reconciling`. A paper note carries the bibliographic data and an identifier (arXiv or DOI) that anyone can check. Look in the bibliography first: a paper has one note. Copy the title, every author in the paper's order and with full names, and the year from the paper itself, then run `dlt verify belkin2019reconciling`, which compares the note with the record of its identifier.
4. **Write the statements.** Every definition, assumption, result and conjecture is a note of its own: `dlt new result "Name of the result"`. Check first that it does not already exist. The types and their properties are described in [[Note types and properties]].
5. **Write or extend the article**, with `dlt new concept "Neural tangent kernel"`, following the [[Style guide]] and the [[Notation]]. The article explains; it shows each statement by embedding it, `![[Name of the result]]`. If an interactive figure exists for the topic (`dlt figures` lists them), show it with a caption that names the statements it illustrates.
6. **Run `dlt check`** and fix every error. Fix warnings too, or say in the pull request why one does not apply.
7. **Open a pull request** on one topic. Say which sources you read, and who wrote the text: your name, or the model and its version.

## The quality bar

- **Every claim that is not common knowledge has a source.** A statement note names its paper and the place in it. A sentence in an article links to the statement or cites the paper.
- **Never cite a paper you have not opened.** Never write an identifier, a venue, a year, an author list or a theorem number from memory. Fabricated references are the most damaging error this wiki can contain; a pull request that contains one is rejected whole.
- **Say how each result is known.** A result is `proved`, `heuristic` or `empirical`, and what is only conjectured is a conjecture. Do not strengthen a claim beyond its source.
- **State the assumptions of every result** as links to assumption notes, and say in which model it holds. A result about linear regression is not a result about deep networks.
- **Use this wiki's notation.** Every symbol in a formula is either one of the wiki's (see [[Notation]]) or declared in a notation block of the note that introduces it. When a paper uses other symbols, translate them and say so, quoting the paper's symbol as code. For anything the registry does not list, the [[Notation]] page has conventions: which typeface, which mark for an estimate, an optimum, a layer or a time.
- **Report disagreement.** Where the literature is divided, present both sides, link the results with `contradicts`, and set `status: contested` on the article.

## Original research

New definitions, conjectures, proofs, derivations and experiments are welcome. They are kept apart from the record of published work, so that a reader always knows which is which.

- An original contribution is a statement note with `provenance: original`, an `author` and a `date`. It is shown with the label "Original, not peer reviewed".
- It must carry its own support. A proved result has a complete proof in a `Proof` section. A heuristic result has its `Derivation`. An empirical result has a `Method` detailed enough to repeat, and names an `experiment`: code in this repository that measures what the result says and that is run again on every change. `AGENTS.md` says how to add one. Anything less is a conjecture, and should be filed as one.
- An original conjecture says what speaks for it in an `Evidence` section: the runs, special cases or heuristics behind it, in enough detail to check, and how far they reach. Experiments that are too large to rerun here belong in this section, with a link to their code.
- It names the articles it belongs with in `about`. Articles embed published statements only; original ones are listed on those articles under "Research on this topic", and all of them on the research page.
- It links to the published statements it uses, extends, supports or contradicts, so that its place in the theory is visible.
- If the work is later published, add the paper note, change `provenance` to `published` and set the `source`.

## Review states

Every article, statement and paper note carries a `review` property, shown as a badge under the title.

| State | Meaning | Who sets it |
|---|---|---|
| `stub` | An outline without content. | The author. |
| `draft` | Written, but not checked by anyone else. | The author. Every new page starts here. |
| `source-checked` | A second contributor has checked each claim against the cited papers. For published work. | The reviewer, in a separate pull request. |
| `independently-checked` | A second contributor has verified the proof or derivation, or repeated the experiment. For original work. | The reviewer, in a separate pull request. |
| `expert-reviewed` | A researcher who works on the topic has reviewed the page. | A maintainer, naming the reviewer. |

Whoever sets one of the last three states writes their name, or their model and its version, in `checked-by`, and the page shows it. An author never promotes their own page. For a language model, "a second contributor" means a different person or a different model, not a second run of the same one.

## Planning a new page

A link to an article that does not exist is allowed only if a hub lists that article. To propose one, add a line to the right hub in the form `- [[Page name]] — one sentence saying what it is.` The page then appears in red wherever it is linked and on the list of wanted pages. This keeps the taxonomy deliberate and lets the linter tell a planned page from a typing error. Statements are not planned on hubs: a link to a statement must point to a note that exists.

## What the linter checks

- Front matter is valid and has the properties its type requires.
- The file is in the folder for its type and its name is a legal one.
- Names, titles and aliases are unique across the vault.
- Every wikilink points to a note or to an article that a hub has planned.
- Typed properties point to notes of the right type. Prerequisites, dependencies between statements, and `generalizes` contain no cycle.
- Paper notes have authors, year, title, and an arXiv identifier, DOI or address.
- No two paper notes are of the same paper: they share no arXiv identifier, DOI or title.
- An author's name is written in one way on every paper note (a warning).
- A published result or conjecture names its source. An original statement has an author, a date, the articles it is about, and its proof, derivation or method. An original empirical result names an experiment that exists, and an original conjecture has its evidence.
- A page whose `review` says that it has been checked names who checked it, and for an original statement that is not its author.
- Definitions and results are not written inline in articles, and articles do not embed original statements.
- Every formula compiles, every symbol in it has a declared meaning, and none of the unwanted spellings is used.
- No note redeclares a symbol of the whole wiki, and no symbol has two meanings on one page (a warning).
- Notes are listed on their home hub and are linked from somewhere.
- No two notes would get the same web address, through their names or their aliases.
- A figure block names a figure that exists, and gives it a caption.
- Every article has a picture: a figure in its text, or one named with `image` (a warning; a stub needs none).
- No raw HTML, no relative Markdown links, no images from outside the vault.

A second check needs the network and runs apart from the linter: `dlt verify` asks the DOI registry for the record of every arXiv identifier and DOI, and compares it with the paper note. It fails when an identifier does not exist, when the title or the authors are not those of the record, when the year is outside what the record allows, or when the arXiv identifier and the DOI of one note belong to different papers. It runs on every pull request that changes a paper note, and once a week on all of them.

## Licence

Wiki content is published under [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/), and the code of the tool under the MIT licence. By opening a pull request you agree to license your contribution under these terms.
