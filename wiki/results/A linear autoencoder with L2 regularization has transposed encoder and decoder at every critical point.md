---
type: result
summary: At every critical point of the reconstruction loss of a linear autoencoder with an L2 penalty on the two layers, the encoder is the transpose of the decoder.
rigor: proved
kind: theorem
provenance: published
source: "[[kunin2019landscapes]]"
locator: "Theorem 2.1"
assumes: ["[[Linear autoencoder (definition)]]", "[[Mean-centered data with distinct nonzero singular values]]", "[[L2 regularization (definition)]]"]
independent-of: [target, initialization, algorithm, regime]
review: draft
---

Consider a [[linear autoencoder (definition)|linear autoencoder]] with bottleneck $m$ on mean-centered data $X$, trained on the sum-penalized loss

$$\mathcal{L}_\sigma(W^{(1)}, W^{(2)}) = \lVert X - W^{(2)} W^{(1)} X \rVert_{\mathrm{F}}^2 + \lambda\bigl(\lVert W^{(1)} \rVert_{\mathrm{F}}^2 + \lVert W^{(2)} \rVert_{\mathrm{F}}^2\bigr)$$

with $\lambda > 0$. Then every critical point of $\mathcal{L}_\sigma$ satisfies

$$W^{(1)} = \bigl(W^{(2)}\bigr)^\top .$$

The symmetry group of the unregularized loss is the general linear group $\mathrm{GL}_k(\mathbb{R})$ of invertible matrices acting on the bottleneck, $(W^{(1)}, W^{(2)}) \mapsto (G W^{(1)}, W^{(2)} G^{-1})$; the source's key idea is that adding the penalty reduces the symmetry group of the loss to the orthogonal group $\mathrm{O}_k(\mathbb{R})$, which preserves the structure of the singular value decomposition. At every critical point of the unregularized loss the two layers are pairs of pseudoinverses, $W^{(1)} = (W^{(2)})^+$.

> [!notation]
> - $G$ — an invertible matrix acting on the bottleneck of the autoencoder.
> - $\mathrm{GL}$ — the general linear group: the invertible matrices.
> - $\mathrm{O}$ — the orthogonal group: the matrices whose transpose is their inverse.

```quote
All critical points of $\mathcal{L}_{\sigma}$ satisfy $W_{1}=W_{2}^{\intercal}.$ [...] Note that without regularization, all critical points are psuedoinverses, $W_{1}=W_{2}^{+}$, as is clear in the scalar case and derived in Section 4.
```

## Proof

In the source, from the two stationarity equations, the matrix $C = (I - W_2 W_1) X X^\top$ is positive semi-definite, and the difference of the two layers, written `A` in the source, obeys $0 = 2A(C + \lambda I)$; since $C + \lambda I$ is positive definite, the difference is zero, that is $W_1 = W_2^\top$. The source gives the proof in full (Section 2.2, with positive definite matrices as reviewed in its Appendix B).

> [!notation]
> - $C$ — the matrix $(I - W_2 W_1) X X^\top$ of the source's proof, in the source's notation.

## Remarks

- The source writes the data matrix with one column per example and its layers as `W_1` (the encoder) and `W_2` (the decoder), so its `W_1` is $W^{(1)}$ here and its `W_2` is $W^{(2)}$; its data matrix is this wiki's $X^\top$. Its loss is the sum of squared errors over the sample and not its average.
- The theorem's assumption that the singular values of the data are positive and distinct is stated "throughout" the source (Section 1) and covers this theorem; the penalty strength needs no condition of its own here.
- The unregularized statement, that every critical point is a pair of pseudoinverses, is the source's remark, citing the derivation in its Section 4. [[plaut2018principal]] report the same fact for the critical points of the unregularized problem, from Baldi & Hornik (1989): setting the gradients to zero, the encoder is the left Moore–Penrose pseudoinverse of the decoder (Section II-G).
- The source reads the theorem as bearing on whether the brain could implement error backpropagation: with tied transposed weights, the encoder of the backward pass is the transpose of the decoder of the forward pass (Section 1, Section 6).