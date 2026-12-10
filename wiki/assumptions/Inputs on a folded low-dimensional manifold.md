---
type: assumption
summary: The inputs are Gaussian latents mapped through a feature matrix and a component-wise non-linearity, so they lie on a low-dimensional manifold folded into the input space.
axis: data
source: "[[goldt2020hidden]]"
locator: "Section II, Eq. (4)"
review: draft
---

The $n$ training inputs are the [[Hidden manifold model (definition)|hidden manifold dataset]]: $x^\mu = \varphi(F^\top q^\mu/\sqrt{D})$, with a feature matrix $F \in \mathbb{R}^{D \times d}$, i.i.d. standard normal latents $q^\mu \in \mathbb{R}^D$ and a folding function $\varphi$ acting component-wise, with $D < d$. The inputs are correlated — they share the $D$-dimensional subspace spanned by the rows of $F$ — and non-Gaussian, but the correlation is entirely through the low-dimensional latents.

```quote
Next we draw $P$ vectors ${\bm{c}}_{\mu}$ with random i.i.d. components drawn from the normal distribution with mean zero and unit variance and collect them in the matrix ${\bm{C}}\in\mathbb{R}^{P\times D}$. The vector ${\bm{c}}_{\mu}$ gives the coordinates of the $\mu$th input on the lower-dimensional manifold spanned by the feature vectors in ${\bm{F}}$. [...] $${\bm{X}}=f\left({\bm{C}}{\bm{F}}/\sqrt{D}\right)\in\mathbb{R}^{P\times N},$$ where $f$ is a non-linear function acting component-wise. In this model, the “world” of the data on which the true label can depend is a $D$-dimensional manifold, which is obtained from the linear span of ${\bm{F}}$ through a “folding” process induced by the nonlinear function $f$.
```

## Remarks

- This is the data condition of [[The hidden manifold dataset is equivalent to a noisy linear model for the local fields of a two-layer network|the Gaussian equivalence result]] and of the analysis of [[Online SGD on the hidden manifold model follows closed integro-differential equations for its order parameters]]; [[gerace2021generalisation]] state the same dataset with the feature matrix transposed.
- It differs from [[Inputs uniform on a compact manifold]]: the manifold here is the image of a linear subspace under a folding map, not a manifold with a uniform measure, and the curvature comes only from $\varphi$.