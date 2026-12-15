---
type: definition
kind: object
summary: An inner product on the space of differences of unembedding vectors under which the directions of causally separable concepts are orthogonal.
source: "[[park2023linear]]"
locator: "Definition 3.1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A **causal inner product** $\langle\cdot,\cdot\rangle_{\mathrm{C}}$ on the space of differences of unembedding vectors of a [[softmax language model]] is an inner product such that

$$\langle \bar g_c, \bar g_{c'}\rangle_{\mathrm{C}} = 0$$

for every pair of causally separable [[concept variable]]s $c$ and $c'$, where $\bar g_c$ and $\bar g_{c'}$ are their [[unembedding concept direction]]s.

```quote
A causal inner product $\langle\cdot,\cdot\rangle_{\mathrm{C}}$ on $\bar{\Gamma}\simeq\mathbb{R}^{d}$ is an inner product such that $\displaystyle\langle\bar{\gamma}_{W},\bar{\gamma}_{Z}\rangle_{\mathrm{C}}=0,$ for any pair of causally separable concepts $W$ and $Z$.
```

> [!notation]
> - $\mathrm{C}$ — the mark of the causal inner product, as in $\langle\cdot,\cdot\rangle_{\mathrm{C}}$.
> - $M$ — the symmetric positive definite matrix of a causal inner product: $\langle \bar g, \bar g'\rangle_{\mathrm{C}} = \bar g^\top M \bar g'$.
> - $G$ — the matrix whose columns are the canonical unembedding representations of $D$ mutually causally separable concepts.
> - $D_0$ — the diagonal matrix with positive entries that a causal inner product is identified up to.
> - $\gamma$ — the unembedding vector of a word sampled uniformly at random from the vocabulary.
> - $\mathrm{Cov}(\gamma)$ — the covariance of $\gamma$.

## Remarks

The source writes the space of differences of unembedding vectors as `\bar{\Gamma}`, which is $\mathbb{R}^D$ in this note's notation. It writes the concept variables as `W` and `Z`.

A causal inner product need not be the Euclidean one. The source shows that the softmax distribution is unchanged when an invertible linear transformation and a constant are added to the unembedding vectors and the inverse-transpose of the linear part is applied to the embedding vectors, so the model itself does not single out an inner product; it then picks out the causal one by the orthogonality of causally separable concepts. Under an assumption on words sampled uniformly from the vocabulary, the source proves that when a causal inner product exists and there are $D$ mutually causally separable concepts whose canonical unembedding representations form a basis of the space, the matrix of the inner product satisfies $M^{-1} = GG^\top$ and $G^\top \mathrm{Cov}(\gamma)^{-1} G = D_0$ for a diagonal matrix $D_0$ with positive entries; the paper fixes that matrix to the identity, which gives the inner product whose matrix is the inverse of the covariance (Theorem 3.4 and Equation 3.3).
