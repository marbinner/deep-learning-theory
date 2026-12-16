---
type: result
summary: A single multi-head attention layer with h heads of head dimension E memorizes up to h(min(T,E)-1)+1 examples under two linear-independence conditions and a context shorter than the embedding dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[mahdavi2024memorization]]"
locator: "Theorem 1"
about: ["[[Memorization capacity of transformers]]"]
assumes: ["[[Single-layer multi-head attention model (definition)]]", "[[Query vectors have Kruskal rank at least the context length]]", "[[Each context matrix has full row rank]]", "[[Context length is smaller than the embedding dimension]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Consider a [[Single-layer multi-head attention model (definition)|single-layer multi-head attention model]] with $h$ heads of head dimension $E$, embedding dimension $d$, value dimension at least the output dimension and output dimension at least one, and context length $T<d$. Let there be $n$ training examples, each a context of $T$ tokens in $\mathbb{R}^d$ together with a query vector in $\mathbb{R}^d$ and an arbitrary label vector in the output space. If the query vectors satisfy [[Query vectors have Kruskal rank at least the context length|the Kruskal-rank condition]] and each context matrix satisfies [[Each context matrix has full row rank|the full-rank condition]], and

$$n \le h\bigl(\min(T,E)-1\bigr)+1,$$

then there is a setting of the parameters of the layer that [[Memorization of a dataset (definition)|memorizes]] the training set.

```quote
Consider a multi-head attention layer $\mathcal{A}$ with $H$ heads, embedding dimensions $d$, ${d_{v}}\geq{d_{\text{out}}}\geq 1$, and $d_{h}\geq 1$.
Let $\mathcal{T}=\left\{\left(\bm{E}^{(t)},{\bm{e}}^{(t)},\bm{y}^{(t)}\right)\right\}_{t=1}^{T}$ be a training set with context size $n<d$.
Define $r:=\min(n,d_{h})$. If Assumptions 1 and 2 hold, and $T\leq H\left(r-1\right)+1$,
then, there exists a set of parameters ${\bm{\mathcal{W}}}$ such that $\mathcal{A}$ can memorize $\mathcal{T}$.
```

## Proof

The source proves the result in Appendix B. With $h$ heads, define the $n \times hd$ matrix whose rows are the concatenated attention-weighted context averages of the examples. The proof shows by induction on the number of heads that the key and query weights can be chosen so that this matrix has rank at least $\min\{h(\min(T,E)-1)+1, n\}$: each new head fits $\min(T,E)-1$ fresh examples and leaves the rank contributed by the earlier heads unchanged, using the saturation of the softmax on the earlier examples and the two linear-independence conditions. When the matrix has full row rank $n$, the value, output and readout weights solve a linear system that sets every output to its label. The source notes that the rank bound is tight when all contexts are shared and the head dimension is at least the context length (Proposition 2) and that the argument extends to attention with a skip connection (Remark 2 and Appendix C).

## Remarks

- The source writes `H` for the number of heads, `d_h` for the head dimension and `n` for the context length, and `T` for the number of training examples. This wiki writes $h$ for the number of heads (as [[Multi-head attention]] declares it, since $H$ is the Hessian), $E$ for the head dimension, $T$ for the context length and $n$ for the number of examples.
- The conclusion is about the existence of a parameter setting for every labelling, not about whether a training algorithm finds it.
- The assumption $T<d$ is part of the theorem; the source does not claim the same bound when the context length is at least the embedding dimension.
- The source also proves that after one self-attention layer with a skip connection the two data assumptions hold if the data satisfy Assumption 2 and a relaxed Kruskal-rank condition holds on the averaged tokens (Proposition 4), so that the theorem can be applied to a second layer.
