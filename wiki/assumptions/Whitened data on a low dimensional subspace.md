---
type: assumption
summary: The data x in R^D is an orthogonal embedding x = P x̃ of an intrinsic latent x̃ in R^d whose covariance is the identity.
axis: data
source: "[[jin2026understanding]]"
locator: "Section 3.1"
review: draft
---

The ambient data vector $x \in \mathbb{R}^D$ lies in a $d$-dimensional input subspace: $x = P \tilde x$, where $P \in \mathbb{R}^{D \times d}$ is a sub-matrix of a $D \times D$ orthogonal matrix, so $P^\top P = I_d$. The intrinsic latent $\tilde x \in \mathbb{R}^d$ has whitened covariance,

$$\mathbb{E}[\tilde x \tilde x^\top] = I_d.$$

The noise $\varepsilon$ in the model is independent Gaussian noise with covariance $I_D$.

> [!notation]
> - $P$ — the orthogonal embedding matrix from the intrinsic space to $\mathbb{R}^D$.
> - $\tilde x$ — the intrinsic latent vector.
> - $D$ — the ambient dimension of the data.
> - $\varepsilon$ — the noise variable.

```quote
where the data $\bm{x}\in\mathbb{R}^{D}$ is projected from an intrinsic latent $\widetilde{\bm{x}}\in\mathbb{R}^{d}$ via an orthogonal mapping $\bm{x}=P\widetilde{\bm{x}}$.
Here, $P\in\mathbb{R}^{D\times d}$ is an arbitrary sub-matrix of a $D\times D$ orthogonal matrix, such that $P^{\top}P=I_{d\times d}$. [...] To facilitate a tractable analysis, we assume the intrinsic data $\widetilde{\bm{x}}$ is whitened:

$$\Sigma_{\widetilde{x}\widetilde{x}}=\mathbb{E}\left[\widetilde{\bm{x}}\widetilde{\bm{x}}^{\top}\right]=I_{d\times d}$$

(6)
```

## Remarks

- The source develops the main theory for this whitened case and gives a generalization to a general data covariance in Appendix G.
- The source writes ambient dimension $D$ and intrinsic dimension $d$; this note uses $d$ for the input dimension and $D$ for the ambient dimension.
