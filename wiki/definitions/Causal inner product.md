---
type: definition
kind: object
summary: An inner product on the token representation space under which the directions of causally separable concepts are orthogonal.
source: "[[park2023linear]]"
locator: "Definition 3.1"
review: draft
---

A **causal inner product** $\langle\cdot,\cdot\rangle_{\mathrm{C}}$ on the token representation space of a [[softmax language model]] is an inner product such that

$$\langle \bar g_c, \bar g_{c'}\rangle_{\mathrm{C}} = 0$$

for every pair of causally separable [[concept variable]]s $c$ and $c'$, where $\bar g_c$ and $\bar g_{c'}$ are their [[unembedding concept direction]]s.

```quote
A causal inner product $\langle\cdot,\cdot\rangle_{\mathrm{C}}$ on $\bar{\Gamma}\simeq\mathbb{R}^{d}$ is an inner product such that $\displaystyle\langle\bar{\gamma}_{W},\bar{\gamma}_{Z}\rangle_{\mathrm{C}}=0,$ for any pair of causally separable concepts $W$ and $Z$.
```

> [!notation]
> - $\mathrm{C}$ — the mark of the causal inner product, as in $\langle\cdot,\cdot\rangle_{\mathrm{C}}$.

## Remarks

The source writes the space of differences of unembedding vectors as `\bar{\Gamma}`, which is $\mathbb{R}^D$ in this note's notation. It writes the concept variables as `W` and `Z`.

A causal inner product need not be the Euclidean one. The source shows that the softmax distribution of a language model is unchanged by an invertible linear transformation of its representation, so the model itself does not single out an inner product; it then picks out the causal one by the orthogonality of causally separable concepts. Under an assumption on words sampled uniformly from the vocabulary, the source proves that a causal inner product is characterised by the covariance of the unembedding vectors together with a diagonal matrix of positive entries, and it fixes that matrix to the identity, which gives the inner product whose matrix is the inverse of the covariance (Theorem 3.4 and Equation 3.3).
