---
type: result
summary: The gradient of a loss at the equilibrium of a deep equilibrium model is one inverse-Jacobian factor times the derivative of the layer, computed without storing intermediate activations.
rigor: proved
kind: theorem
provenance: published
source: "[[bai2019deep]]"
locator: "Theorem 1"
about: ["[[Deep equilibrium models]]"]
assumes: ["[[Deep equilibrium model]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

Let $z^\star$ be the equilibrium hidden state of a [[Deep equilibrium model]] with layer $f_\theta$ on input $x$, let $y$ be the target, and let $\ell = \ell(\omega(z^\star), y)$ be a loss computed from a differentiable output map $\omega$. Then the gradient of $\ell$ with respect to the parameters $\theta$ or the input $x$ is

$$\frac{\partial \ell}{\partial(\cdot)} = -\,\frac{\partial \ell}{\partial z^\star}\, D_{g_\theta}^{-1}\big|_{z^\star}\, \frac{\partial f_\theta(z^\star; x)}{\partial(\cdot)},$$

where $g_\theta(z; x) = f_\theta(z; x) - z$ and $D_{g_\theta}$ is its Jacobian with respect to $z$ at the equilibrium. The gradient is the same for every root-finding method that reaches the equilibrium, and it needs only $z^\star$, $x$ and $f_\theta$, not the intermediate iterates.

> [!notation]
> - $\omega$ — the output map from the hidden state to the prediction, differentiable.
> - $g_\theta$ — the residual of the equilibrium equation, $g_\theta(z; x) = f_\theta(z; x) - z$.
> - $D_{g_\theta}$ — the Jacobian of $g_\theta$ with respect to $z$, evaluated at the equilibrium.

```quote
(Gradient of the Equilibrium Model) Let $\mathbf{z}_{1:T}^{\star}\in\mathbb{R}^{T\times d}$ be an equilibrium hidden sequence with length $T$ and dimensionality $d$, and $\mathbf{y}_{1:T}\in\mathbb{R}^{T\times q}$ the ground-truth (target) sequence. Let $h:\mathbb{R}^{d}\rightarrow\mathbb{R}^{q}$ be any differentiable function and let $\mathcal{L}:\mathbb{R}^{q}\times\mathbb{R}^{q}\rightarrow\mathbb{R}$ be a loss function (where $h,\mathcal{L}$ are applied in a vectorized manner) that computes

$$\ell=\mathcal{L}(h(\mathbf{z}_{1:T}^{\star}),\mathbf{y}_{1:T})=\mathcal{L}(h(\mathsf{RootFind}(g_{\theta};\mathbf{x}_{1:T})),\mathbf{y}_{1:T}).$$

Then the loss gradient w.r.t. $(\cdot)$ (for instance, $\theta$ or $\mathbf{x}_{1:T}$) is

$$\frac{\partial\ell}{\partial(\cdot)}=-\frac{\partial\ell}{\partial\mathbf{z}_{1:T}^{\star}}\big(J_{g_{\theta}}^{-1}\big|_{\mathbf{z}_{1:T}^{\star}}\big)\frac{\partial f_{\theta}(\mathbf{z}_{1:T}^{\star};\mathbf{x}_{1:T})}{\partial(\cdot)}=-\frac{\partial\ell}{\partial h}\frac{\partial h}{\partial\mathbf{z}_{1:T}^{\star}}\big(J_{g_{\theta}}^{-1}\big|_{\mathbf{z}_{1:T}^{\star}}\big)\frac{\partial f_{\theta}(\mathbf{z}_{1:T}^{\star};\mathbf{x}_{1:T})}{\partial(\cdot)},$$

where $J_{g_{\theta}}^{-1}\big|_{\mathbf{x}}$ is the inverse Jacobian of $g_{\theta}$ evaluated at $\mathbf{x}$.
```

## Proof

The source writes the Jacobian of $g_\theta$ as `J_{g_\theta}`; this note writes $D_{g_\theta}$. The source proves the theorem in Appendix A by implicitly differentiating the equilibrium condition $f_\theta(z^\star; x) = z^\star$ with respect to the parameter or input and solving the resulting linear equation for $\mathrm{d}z^\star/\mathrm{d}(\cdot)$.

## Remarks

- The source states the theorem for a sequence $z^\star_{1:T}$ and writes the loss as $\mathcal{L}$; this note states it for one hidden state and writes the loss $\ell$, as the wiki does for a per-example loss.
- The theorem does not say that the fixed point exists or that the root-finding method converges. Those are conditions on the layer and the algorithm, [[Stable equilibrium layer]] and [[Broyden's method for a fixed point]].
- The source notes that the result is independent of the root-finding algorithm and the internal structure of $f_\theta$ (Section 3.1.2).
