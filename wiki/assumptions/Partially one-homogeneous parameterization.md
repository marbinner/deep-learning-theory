---
type: assumption
summary: The parameter of a particle is an output weight times a position, and its regularizer is the absolute value of the weight times a function of the position, both factors bounded and smooth.
axis: architecture
source: "[[chizat2018global]]"
locator: "Section 3.3"
review: draft
---

The parameter of a particle splits into a real output weight $c$ and a position $\theta$ in a domain $\mathcal{Z}$, so that the parameter space is $\mathcal{W}=\mathbb{R}\times\mathcal{Z}$. The feature map $\Phi$ and the regularizer $V$ of [[The many-particle limit is a Wasserstein gradient flow]] are

$$\Phi(c,\theta)=c\,\psi(\theta),\qquad V(c,\theta)=|c|\,\tilde V(\theta) ,$$

where $\psi$ and $\tilde V$ are bounded and differentiable with Lipschitz differential. Each of the two is positively 1-homogeneous in the output weight alone, which is why the source calls the setting partially 1-homogeneous.

> [!notation]
> - $\mathcal{Z}$ — the domain of the position $\theta$ of a particle.
> - $c$ — the output weight of a particle.
> - $\psi(\theta)$ — the unit's output as a function of the position, in this parameterization.
> - $\tilde V(\theta)$ — the part of the regularizer that depends on the position.

```quote
The domain is $\Omega=\mathbb{R}\times\Theta$ with $\Theta\subset\mathbb{R}^{d-1}$, $\Phi(w,\theta)=w\cdot\phi(\theta)$ and $V(w,\theta)=|w|\tilde{V}(\theta)$ where $\phi$ and $\tilde{V}$ are bounded, differentiable with Lipschitz differential.
```

## Remarks

- The condition covers a single-hidden-layer network with a bounded activation. Lifting the network of [[Mean-field limit (definition)]] writes a neuron as an output weight and a vector that holds the input weights and the bias, with $\psi(\theta)(x)=\varphi\bigl(\theta^\top(x,1)\bigr)$ for an activation $\varphi$; the source takes the regularizer $V(c,\theta)=|c|$, which penalizes the $\ell^1$ norm of the weights ([[chizat2018global]], Section 4.2).
- The source writes the parameter space as `\Omega`, the position domain as `\Theta`, the output weight as `w` and the unit as `\phi`. This note writes them $\mathcal{W}$, $\mathcal{Z}$, $c$ and $\psi$, since $\Omega$, $\Theta$, $w$ and $\varphi$ have other meanings in the wiki.
- The 2-homogeneous case is a different structural condition, not a weaker or a stronger one: there $\Phi$ and $V$ are positively 2-homogeneous in all of the parameter. The source treats the two in Theorems 3.3 and 3.5.
