---
type: result
summary: In the infinite-width limit, the random neural tangent kernel at initialization converges in probability to an explicit deterministic kernel, given by a recursion in the depth.
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2018neural]]"
locator: "Theorem 1"
assumes: ["[[NTK parameterization]]", "[[Wide hidden layers]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Consider a fully connected network of depth $L$ under the [[NTK parameterization]], with a Lipschitz activation $\varphi$, in the limit of [[wide hidden layers]]. At initialization, the neural tangent kernel converges in probability to the deterministic kernel

$$\Theta^{(L)}(x, x') \otimes I,$$

where $I$ is the identity on the output space and the scalar kernel is defined recursively by

$$\Theta^{(1)}(x, x') = C^{(1)}(x, x'), \qquad \Theta^{(l+1)}(x, x') = \Theta^{(l)}(x, x')\,D^{(l+1)}(x, x') + C^{(l+1)}(x, x'),$$

with

$$C^{(1)}(x, x') = \frac{x^\top x'}{d} + \beta^2, \qquad C^{(l+1)}(x, x') = \mathbb{E}\bigl[\varphi(g(x))\,\varphi(g(x'))\bigr] + \beta^2,$$

$$D^{(l+1)}(x, x') = \mathbb{E}\bigl[\psi(g(x))\,\psi(g(x'))\bigr],$$

where both expectations are over a centred Gaussian process $g$ with covariance $C^{(l)}$, and $\psi$ is the derivative of $\varphi$.

```quote
For a network of depth $L$ at initialization, with a Lipschitz nonlinearity $\sigma$, and in the limit as the layers width $n_{1},...,n_{L-1}\to\infty$, the NTK $\Theta^{(L)}$ converges in probability to a deterministic limiting kernel:

$$\Theta^{(L)}\to\Theta^{(L)}_{\infty}\otimes Id_{n_{L}}.$$

The scalar kernel $\Theta^{(L)}_{\infty}:\mathbb{R}^{n_{0}}\times\mathbb{R}^{n_{0}}\to\mathbb{R}$ is defined recursively by

$\displaystyle\Theta^{(1)}_{\infty}(x,x^{\prime})$
$\displaystyle=\Sigma^{(1)}(x,x^{\prime})$

$\displaystyle\Theta^{(L+1)}_{\infty}(x,x^{\prime})$
$\displaystyle=\Theta^{(L)}_{\infty}(x,x^{\prime})\dot{\Sigma}^{(L+1)}(x,x^{\prime})+\Sigma^{(L+1)}(x,x^{\prime}),$

where

$$\dot{\Sigma}^{(L+1)}\left(x,x^{\prime}\right)=\mathbb{E}_{f\sim\mathcal{N}\left(0,\Sigma^{\left(L\right)}\right)}\left[\dot{\sigma}\left(f\left(x\right)\right)\dot{\sigma}\left(f\left(x^{\prime}\right)\right)\right],$$

taking the expectation with respect to a centered Gaussian process $f$ of covariance $\Sigma^{(L)}$, and where $\dot{\sigma}$ denotes the derivative of $\sigma$.
```

> [!notation]
> - $C^{(l)}$ — the covariance of the network output at layer $l$ at initialization: the kernel of the Gaussian process that the output tends to.
> - $D^{(l)}$ — the derivative covariance at layer $l$: the expectation of the product of the activation derivatives.
> - $g$ — the centred Gaussian process with covariance $C^{(l)}$ over which the recurrences average.
> - $\psi$ — the derivative of the activation function, $\psi = \varphi'$.

## Proof

In the source, Appendix A.1, by induction on the depth: split off the last layer, condition on its input, and apply the law of large numbers. The limit is taken sequentially, one hidden layer at a time.

## Remarks

- The source writes `\Sigma^{(l)}` for $C^{(l)}$ and `\dot\Sigma^{(l)}` for $D^{(l)}$; this wiki's $\Sigma$ is the covariance of the inputs. It writes `n_0` for the input dimension, `n_\ell` for the width and `\beta` for the scale of the bias. It writes `\dot\sigma` for the derivative of the activation, which is $\psi$ here.
- The recurrence for $C^{(l)}$ is that of the [[Neural network Gaussian process]]; $D^{(l)}$ is the extra factor of the tangent kernel. The first summand of $\Theta^{(l+1)}$ is the part learned by the lower layers and the second is the part learned by the last layer (Remark 4 of the source).
- A polynomial activation makes the kernel degenerate on the sphere for some input dimensions (Remark 5 of the source); [[The limiting neural tangent kernel is positive definite on the sphere]] treats the non-polynomial case.
