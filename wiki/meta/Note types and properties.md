---
type: meta
aliases: [Schema]
summary: Reference for note types, front matter properties, links and callouts.
---

Every note is a Markdown file that starts with YAML front matter (Obsidian calls these *properties*). The `type` property decides which folder the note lives in and which other properties it may have.

## Types

| `type` | Folder | What it is |
|---|---|---|
| `concept` | `concepts/` | An idea, mechanism, result or hypothesis, such as the neural tangent kernel. |
| `phenomenon` | `phenomena/` | An empirical regularity, stated independently of its explanation. |
| `framework` | `frameworks/` | A mathematical toolkit, such as random matrix theory. |
| `model` | `models/` | A solvable model system, such as the random features model. |
| `architecture` | `architectures/` | A family of networks, such as transformers. |
| `foundation` | `foundations/` | Background mathematics or basic machine learning. |
| `open-problem` | `open-problems/` | A question the field has not answered. |
| `paper` | `papers/` | One publication: its bibliographic data and what it shows. |
| `path` | `paths/` | A guided route through several notes. |
| `hub` | `hubs/` | A curated list of notes on one question or facet. |
| `meta` | `meta/` | A page about the wiki itself. |

## File names

The file name is the name of the note, and it is what wikilinks use. Write it as a short noun phrase in sentence case: `Neural tangent kernel.md`. Use only ASCII letters, digits, spaces and `- , ' ( )`. If the proper title needs other characters, put it in `title`. Paper notes are named by citation key: the first author's surname, the year and the first significant word of the title, in lower case, as in `belkin2019reconciling.md`.

## Properties

| Property | Used by | Meaning |
|---|---|---|
| `type` | all | One of the types above. Required. |
| `summary` | all | One sentence, at most 240 characters, that says what this is. Required. It is shown under the title, in search results and in link previews. |
| `title` | all | Display title, if it differs from the file name. Required for papers. |
| `aliases` | all | Other names that should resolve to this note: abbreviations, synonyms, plurals. |
| `home` | theory notes | The hub or hubs the note belongs to. Required. |
| `prerequisites` | theory notes, paths | Notes a reader should know first. Must not form a cycle. |
| `frameworks` | theory notes | The frameworks the note uses. |
| `models` | theory notes | The model systems it is studied in. |
| `architectures` | theory notes | The architectures it concerns. |
| `explains` | theory notes | The phenomena it explains. |
| `status` | concept, phenomenon, open-problem | How well the field understands the subject. Required. |
| `review` | theory notes, papers | How far the page has been checked. Required. See [[Contributing]]. |
| `authors`, `year`, `venue` | paper | Bibliographic data. Authors are full names, as `First Last` or `Last, First`. |
| `arxiv`, `doi`, `url` | paper | Identifiers. At least one is required. Write the arXiv identifier in quotes. |

"Theory notes" are the types concept, phenomenon, framework, model, architecture, foundation and open-problem. Properties that hold links are written as quoted wikilinks:

```yaml
home: "[[Generalization]]"
prerequisites: ["[[Bias-variance decomposition]]", "[[Interpolation]]"]
```

The values of `status`:

| Value | Meaning |
|---|---|
| `established` | The central claims are proved or have been reproduced many times. |
| `partial` | Understood in restricted settings; open in general. |
| `contested` | The literature disagrees about the claim or its explanation. |
| `open` | Largely unexplained. |

## Links

Link to another note with a wikilink: `[[Double descent]]`. Matching ignores case, so `[[double descent]]` works in the middle of a sentence. A suffix written directly after the link becomes part of it, as in `[[kernel method]]s`. Use `[[Double descent|another text]]` to show different text and `[[Double descent#History]]` to link to a section.

A link to a paper note is a citation. Written as `[[belkin2019reconciling]]`, it is displayed as "Belkin et al. 2019", and the paper is added to the page's reference list.

External addresses use ordinary Markdown links. Do not use Markdown links between notes.

## Callouts

Callouts are Obsidian's boxed blocks. The wiki uses them to mark the standing of a statement. The first line names the type and gives a title; the title of a result should contain its citation.

```markdown
> [!theorem] Benign overfitting in linear regression ([[bartlett2020benign]])
> Statement, with its assumptions.
```

| Callout | Use it for | Needs a citation |
|---|---|---|
| `claim` | The idea of the page in one sentence, at the very top. | no |
| `definition` | A definition. | no |
| `theorem`, `proposition`, `lemma` | A statement proved under stated assumptions. | yes |
| `heuristic` | A derivation that is not rigorous, such as a replica calculation. | yes |
| `empirical` | An experimental observation. | yes |
| `conjecture` | A statement proposed in the literature and not proved. | yes |
| `contested` | A claim the literature disagrees about. | yes |
| `open` | An open question. | no |
| `intuition`, `example`, `note`, `warning` | Explanation. | no |
| `proof` | A proof or proof sketch. Write `[!proof]-` to fold it by default. | no |
| `question` | A check-your-understanding question. Write `[!question]-` and put the answer in the body. | no |

## Mathematics

Inline mathematics goes between single dollar signs and displayed mathematics between double dollar signs. Formulas are compiled when the site is built, and a formula that does not compile fails the check. Use standard LaTeX only, with no custom macros, so that the same source renders in Obsidian. Symbols follow the [[Notation]].

## Figures

Images are stored in `assets/` inside the vault and embedded as `![[file.png|Description of the image]]`. An interactive figure is requested with a fenced block:

````markdown
```widget
id: double-descent-random-features
```
````

The site replaces the block with the figure of that name; Obsidian shows the block as it is.
