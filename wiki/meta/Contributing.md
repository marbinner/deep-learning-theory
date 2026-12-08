---
type: meta
summary: How to add or improve a page, for people and for language models.
---

The wiki is a folder of Markdown files, `wiki/`, in a public Git repository. Each file is one note. The folder is an [Obsidian](https://obsidian.md) vault, so it can be opened and edited there, and the website is generated from it. Changes arrive as pull requests. A linter, `dlt check`, runs on every pull request and must pass.

## The workflow

1. **Pick something.** A red link (run `dlt wanted` for the list, most linked first), a page marked *stub* or *draft*, or an entry under [[Open problems]].
2. **Create the note.** `dlt new concept "Neural tangent kernel"` copies the template for that type into the right folder. The types are described in [[Note types and properties]].
3. **Read the sources.** Write from the papers themselves, opened and read, not from memory and not from secondary summaries.
4. **Add a paper note for every paper you cite**, with `dlt new paper belkin2019reconciling`. A paper note carries the bibliographic data and an identifier (arXiv or DOI) that anyone can check.
5. **Write the page** following the [[Style guide]] and the [[Notation]].
6. **Run `dlt check`** and fix every error. Fix warnings too, or say in the pull request why one does not apply.
7. **Open a pull request** on one topic. Say which sources you read, and, if a language model wrote the text, which model.

## The quality bar

- **Every claim that is not common knowledge cites a paper note.** A statement without a source will be removed.
- **Never cite a paper you have not opened.** Never write an identifier, a venue, a year or an author list from memory. Fabricated references are the most damaging error this wiki can contain; a pull request that contains one is rejected whole.
- **Mark the standing of each result** with the callouts described in [[Note types and properties]]: theorem, heuristic derivation, empirical finding, conjecture, contested.
- **State the assumptions of every theorem**, and say in which model it was proved. A result about linear regression is not a result about deep networks.
- **Report disagreement.** Where the literature is divided, present both sides and set `status: contested`.
- **Reference pages report published work only.** Your own conjectures, derivations and experiments do not belong in them.

## Review states

Every page that states theory carries a `review` property, shown as a badge under the title.

| State | Meaning | Who sets it |
|---|---|---|
| `stub` | An outline without content. | The author. |
| `draft` | Written, but not compared with its sources by anyone else. | The author. Every new page starts here. |
| `source-checked` | A second contributor has checked each claim against the cited papers. | The reviewer, in a separate pull request. |
| `expert-reviewed` | A researcher who works on the topic has reviewed the page. | A maintainer, naming the reviewer. |

An author never promotes their own page.

## Planning a new page

A link to a page that does not exist is allowed only if a hub lists that page. To propose a page, add a line to the right hub in the form `- [[Page name]] — one sentence saying what it is.` The page then appears in red wherever it is linked and on the list of wanted pages. This keeps the taxonomy deliberate and lets the linter tell a planned page from a typing error.

## What the linter checks

- Front matter is valid and has the properties its type requires.
- The file is in the folder for its type and its name is a legal one.
- Names, titles and aliases are unique across the vault.
- Every wikilink points to a note or to a page that a hub has planned.
- Typed properties point to notes of the right type, and prerequisites contain no cycle.
- Paper notes have authors, year, title, and an arXiv identifier, DOI or address.
- Every formula compiles.
- Result callouts cite a paper. Notes are listed on their home hub and are linked from somewhere.
- No raw HTML, no relative Markdown links, no images from outside the vault.
