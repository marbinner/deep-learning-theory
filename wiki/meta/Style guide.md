---
type: meta
summary: How articles are structured and written, so that the wiki reads as one work.
---

The reader knows how neural networks are built and trained, and has undergraduate linear algebra, probability and calculus. They may not know the particular subfield. Write so that this reader can follow every step, and so that a specialist finds nothing wrong.

## The ladder

Every theory article has the same shape, so that a reader can stop at the depth they need.

1. **The claim in one sentence**, in a `claim` callout at the very top.
2. **A lead paragraph**: what the thing is, why it matters, where it sits.
3. **A figure**, interactive where possible, that lets the reader see the effect before reading the mathematics.
4. **The smallest model that shows it**, worked through. Most ideas in deep learning theory have a toy setting in which they can be seen exactly; find it and use it.
5. **The formal statement**, in a `theorem` callout, with every assumption stated.
6. **Evidence and limits**: where the result has been tested, where it fails, who disagrees and why.
7. **Relations** to other ideas, and what is still open.
8. **Check your understanding**: two or three questions with folded answers.

The templates lay out these sections. A stub may leave most of them empty; a finished page has all of them or a reason for each omission.

## Writing

- Say the main thing first, in the page and in each section.
- Define every symbol where it first appears, and follow the [[Notation]].
- Prefer a worked example to a general statement, and give the general statement after it.
- State what a result does *not* show. The gap between a toy model and a real network is part of the content.
- Give numbers and conditions in place of adjectives: "for width above the number of samples", not "for wide networks".
- Write "we" for steps the reader takes with you, and name the authors for claims that are theirs.
- Keep sections short. If a section grows past a screen or two, it is probably a separate note.

## Claims and sources

- Attribute every result to the paper that established it, through a link to its paper note.
- Distinguish, in the callout type, what is proved from what is calculated non-rigorously, observed, or conjectured.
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
- Put a proof, or a sketch of one, in a folded `proof` callout so that it does not interrupt the argument.
