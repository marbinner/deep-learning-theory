---
type: definition
kind: property
summary: A learned feature map can be replaced, without changing limiting training and test errors, by a Gaussian map that matches its conditional moments given the projection on a learned direction.
source: "[[dandi2023how]]"
locator: "Section 3.3 and Appendix C.2, equations (135)-(137)"
review: draft
---

Let $\varphi_{\mathrm{CK}}$ be the feature vector of a trained network and let $u \in \mathbb{R}^d$ be a unit vector, the learned direction. Write $z = z_u u + z^\perp$, where $z_u = u^\top z$. The **conditional linear equivalent** feature map is

$$\varphi_{\mathrm{CL}}(z;u) = \mu(z_u) + \Psi(z_u) z^\perp + \Phi(z_u) \xi,$$

where $\xi \sim \mathcal{N}(0, I_m)$ is independent of $z$, and $\mu$, $\Psi$ and $\Phi$ match the conditional first two moments of $\varphi_{\mathrm{CK}}$ given $z_u$:

$$\mu(z_u) = \mathbb{E}[\varphi_{\mathrm{CK}}(z) \mid z_u], \qquad \Psi(z_u) = \mathbb{E}[\varphi_{\mathrm{CK}}(z) (z^\perp)^\top \mid z_u],$$

$$\Phi(z_u) = \operatorname{Cov}[\varphi_{\mathrm{CK}}(z) \mid z_u] - \Psi(z_u)\Psi(z_u)^\top .$$

The trained feature map is **conditionally Gaussian equivalent** to the feature map with $\varphi_{\mathrm{CL}}$ when the training and generalization errors of ridge regression on the two maps converge to the same limits, or jointly converge in distribution with the same limits, for every penalty.

```quote
$$\begin{split}\mu(z_{\bm{v}})&=\mathbb{E}\left[\phi_{\text{CK}}(\bm{z})\mid z_{\bm{v}}\right],\quad\Psi(z_{\bm{v}})=\mathbb{E}\left[\phi_{\text{CK}}(\bm{z})(z^{\bot})^{\top}\mid z_{\bm{v}}\right],\\
\Phi(z_{\bm{v}})&=\Cov\left[\phi_{\text{CK}}(\bm{z})\mid z_{\bm{v}}\right]-\Psi(z_{\bm{v}})\Psi(z_{\bm{v}})^{\top}\end{split}$$
[...]
$$\phi_{\text{CL}}(\bm{z};\bm{v})=\mu\left(z_{\bm{v}}\right)+\Psi(z_{\bm{v}})\bm{z}^{\bot}+\Phi(z_{\bm{v}})\bm{\xi}.$$
[...]
Therefore, $\phi_{\text{CL}}(\bm{z};\bm{v})$ is a Gaussian variable having the same conditional mean, covariance as $\phi_{\text{CK}}(\bm{z};\bm{v})$ and the same corrrelation with ${\boldsymbol{z}}_{\bot}$ as $\phi_{\text{CK}}(\bm{z};\bm{v})$.
```

> [!notation]
> - $\varphi_{\mathrm{CK}}$ — the feature vector of the trained network.
> - $\varphi_{\mathrm{CL}}$ — the conditional linear equivalent feature vector.
> - $u$ — the learned direction on which the conditional distribution is conditioned.
> - $z$ — the input vector; $z_u$ is its projection $u^\top z$ on the learned direction and $z^\perp$ its component orthogonal to $u$.
> - $\xi$ — a standard Gaussian vector independent of the input.
> - $\mu(z_u)$ — the conditional mean of the trained feature vector given $z_u$.
> - $\Psi(z_u)$ — the conditional cross-covariance of the trained feature vector with $z^\perp$ given $z_u$.
> - $\Phi(z_u)$ — the conditional covariance of the trained feature vector given $z_u$, after removing the $\Psi$ term.

## Remarks

- The definition conditions on the projection on a single direction $u$, because the source's Theorem 10 has a one-dimensional learned subspace from a single gradient step; it is a conditional form of [[Gaussian equivalence (definition)]].
- Matching conditional moments is stronger than matching unconditional first two moments: the surrogate keeps the dependence of the mean and covariance on $z_u$ and the correlation with $z^\perp$. The source calls the resulting property the conditional Gaussian equivalence property.
- The source writes the feature map as `\phi`, the learned direction as `\bm{v}` and the Gaussian vector as `\bm{\xi}`; this note writes $\varphi$, $u$ and $\xi$.
