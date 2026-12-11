---
type: result
summary: "A single-head two-layer attention-only transformer can be given weights whose output approaches the empirical bigram frequencies of a Markov chain sequence."
rigor: proved
kind: proposition
provenance: published
source: "[[edelman2024evolution]]"
locator: "Proposition 2.2"
assumes: ["[[Markov chain sequence data (definition)]]"]
shows: ["[[In-context empirical bigram prediction (definition)]]"]
models: ["[[Markov chain sequence data]]"]
architectures: ["[[Transformers]]"]
independent-of: [initialization, objective, algorithm, regime]
review: draft
---

Let $z_1,\dots,z_T$ be [[Markov chain sequence data (definition)|Markov chain sequence data]] with $k$ states. There is a single-head, two-layer attention-only transformer with relative position embeddings and internal dimension $3k$ that can be given weights such that, for every position $i$, its output at $i$ approaches, up to a constant factor, the vector whose $j$-th entry is the number of transitions in the prefix from occurrences of $z_i$ to token $j$:

$$\sum_{i'=2}^{i} \mathbf{1}\{z_{i'}=j\}\,\mathbf{1}\{z_{i'-1}=z_i\}, \qquad j=1,\dots,k .$$

A linear readout of this output gives the empirical bigram frequencies of the prefix. The construction uses one-hot embeddings and relative position embeddings: as a constant in the weights grows without bound, the first layer attends to the previous token and the second layer attends to the earlier positions that followed the current token.

```quote
Proposition 2.2 (Transformer Construction) . A single-head two layer attention-only transformer can find the bigram statistics in the in-context learning markov chain task.
```

## Proof

In the source, in the proof of Proposition 2.2 in Section 2.3. The internal dimension is set to $3k$ and the embeddings are one-hot. The first layer's query matrix is zero, its relative position embedding is nonzero only for an offset of one, and its key matrix sends the token to a large multiple of its own embedding, so with a large enough constant its attention approaches the previous token. The second layer's query and key matrices select the current token and the previous token, so its attention counts, for each earlier position, whether the token before it equals the current token; the value matrix carries the token at that earlier position. In the limit of a large enough constant the output approaches the counts above, and the readout turns them into the empirical bigram frequencies.

## Remarks

- The result is an existence result for weights, not a statement about training. What gradient-based training finds on the task is the subject of the empirical results on this page.
- The source's construction returns probabilities rather than log probabilities; it notes that an affine map with suitable coefficients approximates them closely enough to reach near the Bayes-optimal loss (footnote 1 of Section 2.3).
- The source writes the token at a position as `x_p` and its transition matrix as `\mathcal{P}`; this note uses $z_i$ and $P$, as the definition does.