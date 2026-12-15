---
type: result
summary: "Every Boolean function of N bits is computed exactly by an additive one-layer attention-only model with at most 2 to the N heads, embedding dimension O(N) and O(N)-bit parameters: one head per monomial of the multilinear expansion."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2026head]]"
locator: "Theorem 5"
title: "Every Boolean function of N bits is computed by at most 2^N heads of one attention-only layer"
assumes: ["[[One-layer attention-only Boolean computation]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Under [[One-layer attention-only Boolean computation|one-layer attention-only Boolean computation]], every Boolean function of $N$ bits is computed exactly by an additive model — token embedding plus position embedding — with at most $2^{N}$ heads, embedding dimension $O(N)$ and $O(N)$-bit parameters: one head per monomial of the multilinear (Möbius) expansion of the function, each head detecting sharply the monotone term "every bit of its subset is on", with the query token as its reference. With [[Almost every Boolean function needs Omega(2 to the N over N squared) heads in one attention-only layer|the universal lower bound]], the worst-case head complexity of a single layer is pinned between $\Omega(2^{N}/N^{2})$ and $2^{N}$.

```quote
With enough heads a single attention layer computes an arbitrary Boolean function [...] Proof deferred to Appendix A. [...] The hierarchy of this paper varies one resource, heads, at a fixed depth of one; the sharper question varies depth, asking for the analogue of parity across layers.
```

> [!notation]
> - $N$ — the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.
> - $J$ — the number of heads of the layer; the source writes it `k`, which this wiki gives to a further index or a count.

## Remarks

- The construction is the source's bracket from above; its Lemma 2 shows one additive head approximates a monotone term to error $n\,\mathrm{e}^{-R/2}$ at $O(R)$-bit parameters.
- The bound $2^{N}$ is the number of monomials, far from the counting lower bound; the source names closing the gap an open problem.
- The quote keeps the theorem's sentence with its formulas left out between `[...]`, the sentence deferring the proof, and the closing sentence of Warren's bound, which the counting argument uses; the three passages are contiguous in the source only up to the intervening proofs.