---
type: assumption
summary: The readout vector and weight matrices of a single-layer scalar-output transformer have bounded one-norm and mixed matrix norms.
axis: architecture
source: "[[trauger2023sequence]]"
locator: "Section 4.1"
review: draft
---

For a single-layer scalar-output Transformer there are constants $\varpi,\psi,\mu,\nu>0$ such that the readout vector $w$ has $\lVert w\rVert_1\le\varpi$, the $(1,\infty)$ norm of the transpose of the output matrix is at most $\psi$, the $(1,\infty)$ norm of the transpose of the value matrix is at most $\mu$, and the $(1,1)$ norm of the combined query-key matrix is at most $\nu$.

```quote
Let $w\in R^{d}$, $W_{c}\in\mathbb{R}^{k\times d}$, $W_{v}\in\mathbb{R}^{d\times k}$, $W_{QK}\in\mathbb{R}^{d\times d}$ $\left\lVert w\right\rVert_{1}\leq B_{w}$, $\left\lVert W_{c}^{T}\right\rVert_{1,\infty}\leq B_{W_{c}}$, and $\left\lVert W_{v}^{T}\right\rVert_{1,\infty}\leq B_{W_{v}}$. Then we have our scalar one layer Transformer as $w^{T}Y_{[CLS]}$ where [...] Let us have the requirements needed for Theorem 4.1 along with $\left\lVert x\right\rVert_{2}\leq B_{x}$ and $\left\lVert W_{QK}\right\rVert_{1,1}\leq B_{W_{QK}}$
```

> [!notation]
> - $\varpi$ — the bound on the one-norm of the readout vector $w$; the source writes `B_w`.
> - $\psi$ — the bound on the $(1,\infty)$ norm of the transpose of the output matrix; the source writes `B_{W_c}`.
> - $\mu$ — the bound on the $(1,\infty)$ norm of the transpose of the value matrix; the source writes `B_{W_v}`.
> - $\nu$ — the bound on the $(1,1)$ norm of the combined query-key matrix; the source writes `B_{W_{QK}}`.

## Remarks

- The source writes the readout vector as `w`, the output matrix as `W_c`, the value matrix as `W_v` and the combined query-key matrix as `W_{QK}`. This note leaves the matrix names in words because $W$ is the weight matrix of a layer in the wiki's notation; the norm bounds are the source's.
- The source's Corollary 4.1.1 adds the bound on the $(1,1)$ norm of the query-key matrix to the conditions of Theorem 4.1 and uses the Euclidean bound on each token; both are stated here. Its $(1,\infty)$ matrix norm is the maximum absolute column sum of the matrix (the largest $\ell_1$ norm of a column).
- The bound [[A single-layer transformer has a Rademacher complexity independent of sequence length]] is the Rademacher complexity obtained from these norm restrictions; the source observes that the dependence on the embedding dimension $d$ is only through logarithms and square roots, never through the sequence length.
