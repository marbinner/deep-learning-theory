---
type: meta
summary: How articles are structured and written, so that the wiki reads as one work.
---

The reader knows how neural networks are built and trained, and has undergraduate linear algebra, probability and calculus. They may not know the particular subfield. Write so that this reader can follow every step, and so that a specialist finds nothing wrong.

## The ladder

Every theory article has the same shape, so that a reader can stop at the depth they need.

1. **The claim in one sentence**, in a `claim` callout at the very top.
2. **A lead paragraph**: what the thing is, why it matters, where it sits.
3. **A figure**, interactive where possible, that lets the reader see the effect before reading the mathematics. Its caption says what was computed and names the statements it illustrates (see [[Note types and properties]]). The first figure of an article is its picture: the page shows it at its top, beside the lead, and a link to the page shows it in its preview. So choose it as the one image that says what the page is about, and write the text so that it reads well without the figure: say in words what the figure shows.
4. **The smallest model that shows it**, worked through. Most ideas in deep learning theory have a toy setting in which they can be seen exactly; find it and use it.
5. **The formal statement**, embedded from its result note, with every assumption stated.
6. **Evidence and limits**: where the result has been tested, where it fails, who disagrees and why.
7. **Relations** to other ideas, and what is still open.

An article explains and connects. The definitions, results and conjectures it relies on are notes of their own, which it embeds (see [[Note types and properties]]). Introduce each embedded statement with a sentence that says why it is there, and follow it with what it means.

The templates lay out these sections, and the linter holds every page to them: a page that is not a stub has each section of its type's template, in the template's order, with something in it. A page may have further sections between them. A section that has nothing to report says so in a sentence.

## Writing

- Say the main thing first, in the page and in each section.
- Define every symbol where it first appears, and follow the [[Notation]].
- Prefer a worked example to a general statement, and give the general statement after it.
- State what a result does *not* show. The gap between a toy model and a real network is part of the content.
- Give numbers and conditions in place of adjectives: "for width above the number of samples", not "for wide networks".
- Write "we" for steps the reader takes with you, and name the authors for claims that are theirs.
- Keep sections short. If a section grows past a screen or two, it is probably a separate note.

## Claims and sources

- Attribute every result to the paper that established it: the result note names its source and where in the source it is found.
- Distinguish what is proved from what is calculated non-rigorously, observed, or conjectured, through the `rigor` of the result note or by filing a conjecture.
- State a result completely in its note: the setting, every assumption, the conclusion. A reader who lands on the note from a search must be able to understand it without the article.
- When you report an experiment, say what was varied, on which architectures and data, and what was held fixed.
- Do not strengthen a claim beyond its source. If the paper says "in certain linear models", so does the page.

## Summaries, names and links

- The `summary` is one plain sentence that would make sense in a list: what the thing *is*, not what the page contains.
- Name notes with a short noun phrase in sentence case, singular where natural: "Neural tangent kernel", "Flat minima".
- Link the first mention of every concept that has, or should have, a page. Do not link the same target repeatedly in one section.
- Before creating a page, check that it does not already exist under another name. If it does, add an alias to it.

## Mathematics

- Use standard LaTeX that both KaTeX and MathJax accept, with no custom macros.
- Display the equations a reader will want to find again; keep short expressions inline.
- A proof belongs in the `Proof` section of its result note. In an article, a sketch can go in a folded `proof` callout so that it does not interrupt the argument.
- When a source uses different symbols, translate them into the [[Notation]] and note the change in the `Remarks` of the statement, with the source's symbol quoted as code.
