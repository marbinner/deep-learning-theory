---
type: paper
title: "Loss Landscapes of Regularized Linear Autoencoders"
authors: ["Daniel Kunin", "Jonathan M. Bloom", "Aleksandrina Goeva", "Cotton Seed"]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML 2019), PMLR 97:3560-3569"
arxiv: "1901.08168"
summary: Characterizes the critical points and minima of three reconstruction losses of a linear autoencoder and proves that the L2-penalized encoder and decoder are transposes at every critical point, relating the minima to probabilistic PCA.
review: draft
---

> [!notation]
> - $G$ — an invertible $m \times m$ matrix acting on the bottleneck of the autoencoder.
> - $\mathrm{GL}$ — the general linear group: the invertible matrices.
> - $\mathcal{I}$ — an index set of principal directions, as the source's theorems write it.
> - $\lVert \cdot \rVert_{\mathrm{F}}$ — the Frobenius norm: the Euclidean norm of the entries of a matrix.
> - $F$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_F$ as the source writes it.
> - $s^2$ — the variance of the corruption noise of Appendix C; the noise elements are sampled from a distribution with mean zero and variance $s^2$.
> - $\gamma$ — the regularization coefficient of the contractive autoencoder of Appendix C.

## What it shows

- The reconstruction loss of the unregularized linear autoencoder depends on the two layers only through their product, is invariant under the action of the general linear group $(W_1, W_2) \mapsto (G W_1, W_2 G^{-1})$, and attains its minimum on a smooth submanifold diffeomorphic to the general linear group of invertible square matrices (Section 1).
- Theorem 2.1 (Transpose Theorem): every critical point of the sum-penalized loss $\mathcal{L}_\sigma = \lVert X - W_2 W_1 X \rVert_F^2 + \lambda(\lVert W_1 \rVert_F^2 + \lVert W_2 \rVert_F^2)$ satisfies $W_1 = W_2^\top$ (Section 2.2).
- Theorem 3.1 (pPCA Theorem): with the penalty strength equal to the noise variance of probabilistic PCA, the critical points of the rescaled sum loss coincide with those of probabilistic PCA (Section 3). The compression of the principal directions with eigenvalues below the penalty to zero is not part of Theorem 3.1: it is the content of Theorem 4.2 and the prose of Section 3.
- Theorem 4.1 (Grassmannian Theorem): the reconstruction loss as a function of $k$-planes has $\binom{m}{k}$ critical points, one at every rank-$k$ principal subspace, and near each is a standard non-degenerate saddle with $\sum_{j=1}^{k}(i_j-j)$ descending directions, counting the pairs of included and excluded principal directions (Section 4.1).
- Theorem 4.2 (Landscape Theorem): the critical points of each of the three losses form a smooth submanifold, parameterized explicitly by index sets of principal directions and invertible or orthogonal frames; for the sum loss only the principal directions with squared singular value above $\lambda$ appear (Section 4.2).
- Theorem 4.4 (Curvature Theorem): near any point on the critical manifold each loss is a standard degenerate saddle with $d_{\mathcal{I}}+(k-\ell)(m-\ell)$ descending directions, $k\ell$ flat directions for $\mathcal{L}$ and $\mathcal{L}_\pi$ and $k\ell-\binom{\ell+1}{2}$ for $\mathcal{L}_\sigma$, the rest ascending; the proof notes that the flat directions are tangent to the critical manifold (Section 4.3).
- The minima of the sum loss have the decoder whose left singular vectors are the principal directions with squared singular value above $\lambda$, compressed by the factor $(1 - \lambda \sigma_i^{-2})^{1/2}$, so an L2-regularized linear autoencoder computes principal component analysis and not merely the principal subspace (Section 3, Section 6.1).
- Experiments: on synthetic data trained with Adam, only the sum loss pulls the encoder and the transposed decoder together (Figure 3), while both the product and the sum losses recover the left singular vectors of $X$ from the trained product (Figure 4); on MNIST test data, only the sum-loss decoder has left singular vectors matching the principal directions (Appendix D.1, Figure 7).
- Appendix C: at $\lambda = n s^2$ the expected loss of a linear denoising autoencoder with iid corruption noise of variance $s^2$ is $\frac{1}{2n}\mathcal{L}_\pi$, and the sum loss with tied weights is the loss of a linear contractive autoencoder at $\lambda = \gamma/2$.

## Limits

All theorems assume that the singular values of the data matrix are positive and distinct, and that the data are mean-centered or that the biases are handled as in Appendix A. The Grassmannian and landscape theorems need the distinctness; the sum-loss results also need the penalty strength distinct from every squared singular value (Theorem 4.2's footnote). The connection to probabilistic PCA is a correspondence of critical points at a matched noise level, not an equivalence of the generative models: the source notes that the generative models differ (Section 3).