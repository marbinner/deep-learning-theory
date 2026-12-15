---
type: result
summary: "In the one-layer attention-only Boolean-computation model, J heads suffice to compute J-bit parity on every input, with an additive embedding: the per-head parity hierarchy is exact."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2026head]]"
locator: "Theorem 2"
assumes: ["[[One-layer attention-only Boolean computation]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Under [[One-layer attention-only Boolean computation|one-layer attention-only Boolean computation]], for every $J\geq 1$ there is a choice of embedding, output matrix and attention and value matrices of a $J$-head instance that computes $J$-bit parity exactly on every input: each head's softmax denominator is made to grow with the Hamming weight of the input, each head's numerator gap an affine function of that weight, and the coefficients follow a partial-fraction choice so that the sum of the $J$ affine-over-linear terms has the sign of parity on every Hamming level. With [[Fewer heads than parity bits cannot compute parity in one attention-only layer|the lower bound]] — $J$ heads cannot compute $(J+1)$-bit parity, so $(J+1)$-bit parity is computable with $J+1$ heads and not with $J$ — the inclusion of $J$-head computability in $(J+1)$-head computability is strict at every level: the source's Theorems 1 and 2 together make the head-count classes a strictly increasing chain, and the head count an exact per-head hierarchy.

```quote
For every $k\geq 1$ there is a choice of embedding $\Phi$, matrix $W_{O}$, and attention and value matrices $A_{j},V_{j}$ such that the one-layer $k$-head attention-only transformer above solves $k$-bit parity.
```

## Remarks

- The source's Remark 2 notes the head count is tight: the matching lower bound rules out $J-1$ heads for $J$-bit parity, and the construction attains $J$ with an additive token-plus-position embedding, in embedding dimension $J+3$.
- The construction uses only additive embeddings, which are a special case of the joint embeddings the model allows.