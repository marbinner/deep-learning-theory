---
type: assumption
summary: The activation is a continuous function with finite upper intrinsic dimension, so that the space of functions the network computes is finite dimensional.
axis: architecture
source: "[[venturi2019spurious]]"
locator: "Definition 3"
review: draft
---

The activation $\varphi$ is a [[Continuous activation|continuous]] function from $\mathbb{R}$ to $\mathbb{R}$ with finite upper intrinsic dimension $\dim^\ast(\varphi) < \infty$: the linear space spanned by its filter functions $x \mapsto \varphi(w^\top x)$, $w \in \mathbb{R}^{d}$, is finite dimensional. The source's Lemma 4 says when this happens: the upper intrinsic dimension is finite exactly when $\varphi$ is a polynomial, and then it is at most $O(d^{\deg \varphi})$ in the input dimension $d$.

> [!notation]
> - $\operatorname{dim}^{\star}$ — the upper intrinsic dimension of the activation: the dimension of the linear space spanned by its filter functions $x \mapsto \varphi(w^\top x)$, as $w$ ranges over $\mathbb{R}^{d}$; the source writes it with a star above the letters dim and with the activation and the input dimension as arguments.
> - $\operatorname{deg}$ — the degree of a polynomial: the largest exponent of the variable in it.

```quote
We define the level $n$ upper intrinsic dimension of $\sigma$ as $\mathrm{dim}^{*}(\sigma,n)=\mathrm{\dim}\left(V_{\sigma}\right)=\sup\{\mathrm{dim}^{*}(\sigma,{\mathbf{X}})\st{\mathbf{X}}\in\mathcal{R}_{2}(\sigma,n)\}$. [...] The upper intrinsic dimension $\dim^{*}(\sigma,{\mathbf{X}})$ defined above is therefore the dimension of the functional space spanned by the filter functions $\psi_{\sigma,{\mathbf{v}}}\in L^{2}_{\mathbf{X}}$ or, equivalently, of the image of the map $\Phi:{\boldsymbol{\theta}}\in\Theta\mapsto\Phi(\cdot;{\boldsymbol{\theta}})\in L^{2}_{\mathbf{X}}$.
```

## Remarks

- The source writes the activation `σ` and the input dimension `n`; this note writes the activation $\varphi$, as the wiki does, and the input dimension $d$.
- Lemma 4 of the source says the upper intrinsic dimension of a continuous activation is finite exactly when the activation is a polynomial, and then it is at most $O(d^{\deg \varphi})$ in the input dimension.
- The polynomial activations that matter have small intrinsic dimension: the identity and ReLU are not polynomials but their squares and higher powers are, so a network that computes polynomials of the input has finite intrinsic dimension; see [[The two-layer network with finite intrinsic dimension has no spurious valleys]].