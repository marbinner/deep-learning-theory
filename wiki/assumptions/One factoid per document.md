---
type: assumption
summary: Every document carries at most one factoid, and a document that carries none carries the empty factoid.
axis: data
source: "[[kalai2024calibrated]]"
locator: "Section 4.1, first factoid assumption"
review: draft
---

A document is a finite string of tokens, and $\mathcal{U}$ is the set of documents. Each document carries at most one [[Hallucination|factoid]], given by a surjection $c : \mathcal{U} \to \mathcal{Z}$: a document may describe its factoid in many ways, and many documents may describe the same factoid. A document that carries no factoid is mapped to the empty factoid $\bot$.

```quote
One-per-doc: First, we assume that there is at most one factoid per document by defining a surjective function $f:X\twoheadrightarrow Y$ which extracts a single
factoid with each document, where $f(x)=\bot$ represents the empty fact (to allow for documents with no facts) and assume $\bot\in Y$.
```

> [!notation]
> - $\mathcal{U}$ — the set of documents: the finite strings of tokens.
> - $c$ — the factoid that a document carries, as a map from documents to factoids.

## Remarks

- The source writes the map `f` and the set of documents `X`; this note writes them $c$ and $\mathcal{U}$, because the wiki's $f$ is the function a model computes and its $X$ is the matrix of training inputs.
- The condition is a simplification of real documents, which carry many facts and many statements that are neither facts nor hallucinations. The source says that its bound holds even in this ideal setting.
- The source notes that the surjectivity can always be had by shrinking the set of factoids, so it puts no restriction on the documents.
