---
type: definition
kind: quantity
summary: The fraction of a feature's variance that a decoder recovers from a lower-dimensional linear encoding, measured as one minus the normalized reconstruction error.
source: "[[prieto2026from]]"
locator: "Section 2.1, Eq. (1)"
review: draft
---

For a feature vector $x \in \mathbb{R}^d$ drawn from a distribution, an encoder matrix $E \in \mathbb{R}^{m \times d}$ with $m<d$, and a decoder $\psi:\mathbb{R}^{m}\to\mathbb{R}^{d}$, the **per-feature coefficient of determination** of feature $j$ is

$$\rho_j^2(E,\psi) = 1 - \frac{\mathbb{E}\big[(x_j - \psi(E x)_j)^2\big]}{\operatorname{Var}[x_j]},$$

defined when $\operatorname{Var}[x_j]>0$. It equals one when the decoder recovers feature $j$ without error and is at most one because the squared error is nonnegative; it can be negative.

```quote
Consider $d$ features indexed by $[d]=\{1,\ldots,d\}$ with values $\mathbf{f}=[f_{1},\dots,f_{d}]^{\top}\in\mathbb{R}^{d}$ drawn from a distribution $\mathcal{D}_{\mathbf{f}}$. We consider linear encoders $\mathbf{W}\in\mathbb{R}^{m\times d}$ with $m<d$, which represent each feature along a direction $\mathbf{w}_{i}\in\mathbb{R}^{m}$. Given a decoder $\psi:\mathbb{R}^{m}\to\mathbb{R}^{d}$, we define the per-feature coefficient of determination as
$$R^{2}_{i}(\mathbf{W},\psi)=1-\frac{\mathbb{E}_{\mathcal{D}_{\mathbf{f}}}\big[(f_{i}-\psi(\mathbf{W}\mathbf{f})_{i})^{2}\big]}{\mathrm{Var}_{\mathcal{D}_{\mathbf{f}}}[f_{i}]},$$
```

> [!notation]
> - $\rho_j^2$ — the per-feature coefficient of determination of feature $j$, between $1$ minus the normalized squared error.
> - $\psi$ — the decoder from the $m$-dimensional latent space to $\mathbb{R}^d$.
> - $E$ — the encoder matrix of the autoencoder.

## Remarks

- The source writes the coefficient as `R^2_i`, the feature vector as `\mathbf{f}`, its coordinates as `f_i`, the encoder as `\mathbf{W}`, and the index as `i`; this note writes the coefficient as $\rho_j^2$, the feature vector as $x$, its coordinates as $x_j$, the encoder as $E$, and the feature index as $j$, because $R$ is the wiki's risk and $\rho$ is free.
- The source applies this quantity to both [[Linear superposition|linear]] and [[Non-linear superposition|non-linear superposition]]; its tolerance parameter is written there.
