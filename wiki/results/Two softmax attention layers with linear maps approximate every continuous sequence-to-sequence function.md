---
type: result
summary: Two multi-head attention layers with linear connections, or one such layer followed by a softmax, approximate every continuous sequence-to-sequence function on a compact domain in the L_p norm.
rigor: proved
kind: theorem
provenance: published
source: "[[hu2025universal]]"
locator: "Theorem 3.3 and Corollary 3.3.1"
assumes: ["[[Continuous target on a compact domain]]"]
independent-of: [data, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Let $f$ be a continuous sequence-to-sequence function of compact support, as in [[Continuous target on a compact domain]], and let $\varepsilon > 0$. Then there are linear transformations $A_1, A_2$ — fixed matrices that mix the features before the attention and rearrange the outputs — and two multi-head attention layers such that the composition of the two layers with the linear transformations is within $\varepsilon$ of $f$ in the $L_p$ norm over the inputs. A single multi-head attention layer followed by a softmax function, with linear transformations on its input and a linear readout on its output, does the same: the softmax turns each head's scores into weights, and the readout places the value each head computes at the output entry it belongs to.

```quote
For any continuous function $f:\mathbb{R}^{d\times n}\to\mathbb{R}^{d\times n}$ of compact support $\cal{X}$, and any $\epsilon>0$, we prove that when composed with linear transformations, there exists a two layer multi-head attention ${\rm Attn}_{m}$ stacked with one layer multi-head attention ${\rm Attn}_{m}$, attached with linear connection $A_{1}$ and $A_{2}$, such that

$\displaystyle\|f-{\rm Attn}^{(2)}_{m}\circ A_{2}\circ{\rm Attn}^{(1)}_{m}\circ A_{1}\|_{L_{p}}\leq\epsilon.$
```

## Proof

Theorem 3.3 of [[hu2025universal]], proved by decomposing $f$ into its $dn$ scalar entries, approximating each entry by one multi-head attention layer with a single-head attention layer and linear transformations (their Lemma 3.2, built on the interpolation-selection mechanism of Theorem 3.1), and reassembling the entries with a second multi-head attention layer. Corollary 3.3.1 does the same with a single multi-head attention layer followed by a softmax and a linear readout; Theorem D.1 of their Appendix D gives the two-layer construction of Theorem 3.3 in the $L_\infty$ norm, at the cost of a precision parameter $p=\Omega(n^{5/2})$.

## Remarks

- The construction places linear transformations before and between the attention layers; they are part of what the theorem claims is universal, not a detail that can be dropped without restating the result.
- The error is measured in $L_p$ over the inputs, as in [[A constant-width transformer approximates every continuous permutation-equivariant sequence-to-sequence function]]; an $L_\infty$ version is proved separately (Theorem D.1).
- Unlike the results of [[yun2020transformers]], this one keeps the softmax: the universality does not need hard attention or positional encodings, but it does need the linear connections.
- The theorem is a construction: it says the approximating weights exist, not that training finds them, and it gives no rate in the smoothness of the target.

> [!notation]
> - $\varepsilon$ — the approximation accuracy the theorem reaches.
> - $A$ — a linear transformation of the construction: one of the two placed before and between the attention layers, or the one attached to the attention itself.
