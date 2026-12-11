---
type: result
summary: The left singular vectors of the decoder of a linear autoencoder trained with an L2 penalty on the two layers are the principal directions of the data whose squared singular values are above the penalty, up to sign.
rigor: proved
kind: theorem
provenance: published
source: "[[kunin2019landscapes]]"
locator: "Section 3"
assumes: ["[[Linear autoencoder (definition)]]", "[[Mean-centered data with distinct nonzero singular values]]", "[[L2 regularization (definition)]]"]
independent-of: [target, initialization, algorithm, regime]
uses: ["[[Singular value decomposition (definition)]]"]
review: draft
---

Consider a [[linear autoencoder (definition)|linear autoencoder]] with bottleneck $m$ on mean-centered data $X$ with distinct nonzero singular values, trained on the sum-penalized loss $\mathcal{L}_\sigma$ with penalty strength $\lambda > 0$, and let $m_0$ be the largest index with $s_{m_0}^2 > \lambda$. At every minimum of $\mathcal{L}_\sigma$, the left singular vectors of the decoder $W^{(2)}$ are, up to sign, the principal directions $u_1, \dots, u_{m_0}$ of $X$ with squared singular value above $\lambda$, each multiplied by the shrinkage factor $(1 - \lambda\, s_i^{-2})^{1/2}$. Principal component analysis of the data can therefore be computed by training the regularized autoencoder and taking the [[singular value decomposition (definition)|singular value decomposition]] of its decoder.

```quote
In this paper, we prove that $L_{2}$-regularized LAEs are symmetric at all critical points and learn the principal directions as the left singular vectors of the decoder.
```

## Proof

In the source, from the Transpose Theorem (Theorem 2.1) and the Landscape Theorem (Theorem 4.2): at the minima the decoder is the orthogonal projection onto the span of the principal directions with squared singular value above $\lambda$, followed by a compression of each of them by the factor $(1 - \lambda\, s_i^{-2})^{1/2}$ and an orthogonal mixing of the latent coordinates (Section 3). The singular value decomposition of that product has the left singular vectors $u_i$ of $X$ as its left singular vectors. The source states the same in its Section 6.1: "the Landscape Theorem for $\mathcal{L}_{\sigma}$ implies those principal directions of $X$ with eigenvalues greater than $\lambda$ coincide with the top left singular vectors of the trained decoder".

## Remarks

- The source writes the data matrix with one column per example and its decoder as `W_2`; this wiki writes the data matrix with one row per example and the decoder as $W^{(2)}$, so its principal directions are the left singular vectors of $X$ here, and its decoder is $d \times m$ where the source's is $m \times k$.
- Without the penalty this is false: the unregularized loss is invariant under invertible linear maps of the bottleneck, so the trained weights span the principal subspace but their singular vectors need not be the principal directions ([[plaut2018principal]] state this as background, citing Bourlard & Kamp 1988 and Baldi & Hornik 1989). Plaut's proposal to recover the loading vectors from the singular vectors of the trained decoder was stated as a hypothesis whose earlier proof was erroneous, and [[kunin2019landscapes]] attribute the recovery in his experiments to the $L_2$ regularization used in training (Section 1 of the source).
- The directions with $s_i^2 < \lambda$ do not appear in the decoder at all: the penalty collapses them, so the autoencoder recovers only the principal directions above the penalty, and the number of them is set by $\lambda$ and not by the bottleneck alone. The case $s_i^2 = \lambda$ does not arise: the source assumes for the sum loss that the penalty strength is distinct from every squared singular value (Theorem 4.2's footnote).
- The source checks the claim empirically: on the MNIST test set trained with Adam, only the decoder of the sum-loss autoencoder has left singular vectors matching the principal directions up to sign (Appendix D.1, Figure 7), and on synthetic data the trained product is consistent with the Landscape Theorem (Section 5.1, Figure 4).