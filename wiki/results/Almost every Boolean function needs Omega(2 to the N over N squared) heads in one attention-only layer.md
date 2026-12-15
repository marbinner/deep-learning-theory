---
type: result
summary: "A one-layer J-head attention-only model with any joint embedding computes at most 2^{O(J N^2)} Boolean functions of N bits, so a 1-o(1) fraction of them need Omega(2^N / N^2) heads even with unbounded dimension and precision."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2026head]]"
locator: "Theorem 7"
assumes: ["[[One-layer attention-only Boolean computation]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Under [[One-layer attention-only Boolean computation|one-layer attention-only Boolean computation]], a one-layer $J$-head instance with any joint embedding — any token embedding, any dimension, any precision — computes at most $2^{O(JN^{2})}$ Boolean functions of $N$ bits, where $J$ is the number of heads and $N$ the number of input bits. Counting with Warren's sign-pattern bound on the polynomial system the model defines after clearing denominators, a $1-o(1)$ fraction of all $2^{2^{N}}$ Boolean functions therefore need $\Omega(2^{N}/N^{2})$ heads: for almost every function, many heads in parallel are unavoidable even when the analog resources are free. The counting argument is blind to both analog resources, so the bound holds for every dimension and precision.

```quote
The number of Boolean functions [...] computable by a one-layer $k$-attention-only transformer (with a joint embedding, at any dimension and any precision) is at most [...] even with unbounded embedding dimension and unbounded precision.
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `k`, which this wiki gives to a further index or a count.
> - $N$ — the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.

## Remarks

- The bound is a counting argument and produces no explicit witness: the source's Conclusion names exhibiting an explicit, natural family with exponential head complexity as the open problem.
- The upper bound of [[Every Boolean function of N bits is computed by at most 2 to the N heads of one attention-only layer]] gives $2^{N}$ heads for every function, so the worst case is pinned to within a polynomial factor of $N$; closing that gap is also named open.