---
type: definition
kind: object
summary: Three retrieval tasks over contexts of about 32,000 tokens in document, code and structured-data form, with forward, backward and bidirectional retrieval.
axis: [data, target]
source: "[[an2024make]]"
locator: "Section 3.2"
review: draft
---

**Long-context retrieval probing** is a family of three retrieval tasks whose input contexts are about 32,000 tokens long and whose questions ask for a piece of information that stands at a known position in the context. The three contexts are a list of natural-language sentences, a list of Python functions, and a list of structured entities with an identifier, a label and a description. They differ in the direction in which the answer stands from the words of the query: in the document task the answer contains words both before and after the given piece, in the code task the name of a function precedes its definition, and in the entity task the label and description follow the identifier. Each task has about 3,000 examples.

```quote
Our retrieval-based VaL Probing considers three context styles (document, code, and structured-data context) and three retrieval patterns (forward, backward, and bi-directional retrieval). Each context in VaL Probing contains $\sim$32K tokens, and each task contains $\sim$3K examples.
```

## Remarks

The document task is scored by word-level recall and the other two by exact-match accuracy, the entity task counting a match of either the label or the description. The family is designed as a harder alternative to the needle-in-the-haystack task, which the paper argues is passed by models that still fail to use the middle of their context.
