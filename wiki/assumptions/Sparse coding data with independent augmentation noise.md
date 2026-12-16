---
type: assumption
summary: "Inputs lie along orthonormal latent feature directions with a class feature, a subclass feature, a random irrelevant feature and independent noise; an augmentation keeps the features and resamples the noise."
axis: [data, target]
source: "[[xue2023which]]"
locator: "Section 3.1 and Section 3.2"
review: draft
---

The data distribution generates each example $(x,y,y_{\mathrm{sub}})$ as $x=u+\xi$, where $u=(y\psi_1+\mu_1)v_1+(y_{\mathrm{sub}}\psi_2+\mu_2)v_2+(\rho_k\psi_k+\mu_k)v_k$ for an irrelevant feature index $k$ uniform on $\{3,\dots,\kappa\}$ and independent uniform signs $y,y_{\mathrm{sub}},\rho_k$; the vectors $v_1,\dots,v_d$ are orthonormal, $v_1$ is the class feature, $v_2$ the subclass feature, and the noise $\xi$ is uniform over $\sigma_\xi v_1,\dots,\sigma_\xi v_d$. The dataset is balanced over combinations of $(y,y_{\mathrm{sub}},k,\rho)$ as in Assumption 3.1. An augmentation of $x=u+\xi$ is $\mathscr{A}(x)=u+\xi'$ with $\xi'$ an independent copy of the noise, and each example has $a$ augmentations.

```quote
We define data distribution $\mathcal{D}_{\text{orig}}$ below. Each example $(\bm{x},y,y_{\text{sub}})\in\mathcal{D}_{\text{orig}}$ is generated as follows:
[...]
We assume features and noise form an orthonormal basis of $\mathbbm{R}^{d}$, i.e., a set of unit orthogonal vectors $\{\bm{v}_{1},\dots,\bm{v}_{d}\}$ in $\mathbbm{R}^{d}$.
[...]
We consider the following augmentation strategy: given an example $\bm{x}=\bm{u}+\bm{\xi}$, its augmentation is given by $\mathscr{A}(\bm{x})=\bm{u}+\bm{\xi}^{\prime}$,
where $\bm{\xi}^{\prime}$ is a new random variable from $\mathcal{D}_{\xi}$
independent of $\bm{\xi}$.
```

> [!notation]
> - $u$ — the noiseless part of an input, determined by the features.
> - $\mathscr{A}$ — the augmentation map.
> - $y_{\mathrm{sub}}$ — the subclass label in $\{-1,1\}$.
> - $v_k$ — the $k$-th latent feature direction, with $v_1$ the class feature and $v_2$ the subclass feature.
> - $\psi_k$ — the strength of feature $k$.
> - $\mu_k$ — the mean of feature $k$.
> - $\rho_k$ — the sign of the irrelevant feature.
> - $\xi$ — the noise vector.
> - $\kappa$ — the number of latent features.
> - $a$ — the number of augmentations per example.

## Remarks

The source sets $\mu_2=0$ and all other means except $\mu_2$ to zero for Theorem 5.1; its main results for class collapse allow $\mu_2\ne 0$. The condition is joint on data and target because the latent directions determine both the input distribution and the labels. The source writes the feature strengths as `\phi_k` and the augmentations per example as `m`.
