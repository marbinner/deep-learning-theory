---
type: result
summary: The minima of the sum-penalized loss of a linear autoencoder are the maximum a posteriori estimates of the model with a Gaussian prior on the two layers, and they compress the principal directions below the penalty to zero.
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

Consider a [[linear autoencoder (definition)|linear autoencoder]] with bottleneck $m$ on mean-centered data $X$ with distinct nonzero singular values $s_1 > \dots > s_d > 0$ and left singular vectors $u_1, \dots, u_d$ (the principal directions), trained on the sum-penalized loss $\mathcal{L}_\sigma$ with penalty strength $\lambda > 0$, distinct from every squared singular value. Let $m_0$ be the largest index with $s_{m_0}^2 > \lambda$. Then the minima of $\mathcal{L}_\sigma$ have the decoder

$$W^{(2)} = \sum_{i=1}^{m_0} \bigl(1 - \lambda\, s_i^{-2}\bigr)^{1/2}\, u_i\, q_i^\top ,$$

where $q_1, \dots, q_m$ are orthonormal vectors: the decoder maps the latent coordinates to the span of the first $m_0$ principal directions and shrinks direction $i$ by the factor $(1 - \lambda\, s_i^{-2})^{1/2}$, and no principal direction with $s_i^2 < \lambda$ appears in it at all. The loss $\mathcal{L}_\sigma$ is the negative log posterior of the Bayesian model with $W^{(1)}$ and $(W^{(2)})^\top$ drawn independently from a Gaussian prior of variance $\lambda^{-1}$, so the minima are the maximum a posteriori estimate of that model. Separately, with $\lambda$ equal to the noise variance of probabilistic PCA, the critical points of the rescaled loss

$$\mathcal{L}^0_\sigma(W^{(1)}, W^{(2)}) = \mathcal{L}_\sigma\bigl(W^{(1)} (X X^\top)^{-1/2},\, (X X^\top)^{-1/2} W^{(2)}\bigr)$$

coincide with the critical points of probabilistic PCA (Theorem 3.1); the generative model behind $\mathcal{L}^0_\sigma$ is not the generative model of probabilistic PCA, so the correspondence is of critical points, at a matched noise level.

```quote
Theorem 4.2 shows that the minima of $\mathcal{L}_{\sigma}$, or equivalently the MAP of the Bayesian model, are such that $W_{2}$ is the orthogonal projection onto the top $k$ principal directions followed by compression in direction $i$ via multiplication by the factor $(1-\lambda\sigma_{i}^{-2})^{\frac{1}{2}}$ for $\sigma_{i}^{2}>\lambda$ and zero otherwise. Notably, for principal directions with eigenvalues dominated by $\lambda$, all information is lost no matter the number of data points.
```

## Proof

In the source, from the Transpose Theorem (Theorem 2.1) and the Landscape Theorem (Theorem 4.2), the minima of $\mathcal{L}_\sigma$ take the form above with $O$ orthogonal (Section 3, equation (2)); the correspondence with probabilistic PCA is Theorem 3.1, proved by the substitution that rescales the two layers by $(X X^\top)^{\mp 1/2}$ and compares the two sets of critical points.

## Remarks

- The source writes the data matrix with one column per example, its bottleneck as `k`, its singular values as `\sigma_i` and the noise variance of probabilistic PCA as `\sigma^2`; this wiki writes the data matrix with one row per example, the bottleneck as $m$, the singular values as $s_i$ and the noise variance as it is named here, and it writes the penalty strength $\lambda$ as the source does. The rescaling by $(X X^\top)^{-1/2}$ is in the source's orientation; in this wiki's it is the same rescaling of the two layers.
- The statement that the minima are the maximum a posteriori estimate is the source's: $\mathcal{L}_\sigma$ is the negative log posterior of the model with $W^{(1)}$ and $(W^{(2)})^\top$ drawn independently from a Gaussian prior of variance $\lambda^{-1}$ (Section 3). The source notes that the generative model differs from that of probabilistic PCA, and gives the scalar example.
- The collapse of the directions with $s_i^2 < \lambda$ is the same phenomenon as in probabilistic PCA, where directions whose eigenvalues fall below the noise variance are compressed away, and the source reads the penalty strength as corresponding to the noise variance rather than its inverse ([[kunin2019landscapes]], Section 3). The case $s_i^2 = \lambda$ does not arise: the source assumes for the sum loss that the penalty strength is distinct from every squared singular value (Theorem 4.2's footnote).
- The theorem is about the minima of the loss and not about what an optimizer reaches; the source's Curvature Theorem (Theorem 4.4) says that gradient descent with a small enough learning rate reaches a global minimum (Section 5).

> [!notation]
> - $m_0$ — the largest index of a principal direction whose squared singular value is above $\lambda$.
> - $q_i$ — the $i$-th of the orthonormal vectors that mix the latent coordinates in the decoder's expression; the source writes them as the columns of an orthogonal matrix.