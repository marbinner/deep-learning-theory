---
type: assumption
summary: "In a neighbourhood of an affine set of weights the loss has three continuous derivatives, its first two derivatives and the second derivatives of the diffusion matrix are Lipschitz, and so is the square root of the diffusion matrix."
axis: objective
source: "[[chen2023stochastic]]"
locator: "Theorem 4.2"
review: draft
---

Let $\mathcal{S}$ be an affine subset of $\mathbb{R}^p$. In the open set of parameters at distance less than some $c>0$ from $\mathcal{S}$:

- the training loss $\mathcal{L}$ has three continuous derivatives, and its first and second derivatives are Lipschitz;
- the second derivatives of the entries of the diffusion matrix $D(\theta)$ are Lipschitz;
- the entries of the square root $D(\theta)^{1/2}$ are Lipschitz.

```quote
Suppose $\mathcal{L}:A_{c}\to\mathbb{R}$ is a $C^{3}$-function whose first and second-order derivatives are $L$-Lipschitz continuous. $D:A_{c}\to\mathbb{R}^{d\times d}$ is the diffusion matrix such that the second-order derivatives of its elements are $L$-Lipschitz continuous. Furthermore, we assume that all the elements of $\sqrt{D}:A_{c}\to\mathbb{R}^{d\times d}$ are $L$-Lipschitz continous.
```

> [!notation]
> - $\mathcal{S}$ — an affine set of parameters.
> - $c$ — the distance from $\mathcal{S}$ within which the conditions hold.
> - $D(\theta)$ — the diffusion matrix of the stochastic differential equation: half the covariance of the noise per unit of time.

## Remarks

- The bounds have to hold along the whole of $\mathcal{S}$, which can be unbounded.
- A network with ReLU activations does not have a loss with three continuous derivatives.
