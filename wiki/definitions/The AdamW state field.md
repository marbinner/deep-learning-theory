---
type: definition
kind: object
summary: The autonomous vector field on the full state of position and both moment estimates that the bias-corrected updates of stochastic AdamW track in the small-step limit, with the weight decay entering the position equation.
axis: trajectory
source: "[[wang2026residence]]"
locator: "Section 3.1, the autonomous field after the memory limits"
review: draft
---

The **AdamW state field** is the autonomous vector field on the full state $z = (x, m, v)$ of [[AdamW]] — the position $x$, the first-moment estimate $m$ and the second-moment estimate $v$ — that the bias-corrected moment updates track in the small-step limit:

$$\Phi(x, m, v) = \bigl( -m/(\varepsilon + \sqrt{v}) - \lambda x,\; a(\nabla \mathcal{L}(x) - m),\; b(\Psi(x) - v) \bigr),$$

with $\mathcal{L}$ the training objective, $\Psi$ the map sending a parameter to the expectation of the entrywise squared sampled gradient there, $a$ and the source's second memory limit the limits of the two memory rates, and $\lambda$ the weight decay. The position equation is the adaptive step of [[Adam]] with the decay added; the moment equations pull the estimates toward the gradient and the squared gradient. A state at which the field vanishes is an equilibrium; the weight decay moves the equilibrium off a critical point of the loss.

```quote
Applying the same limits to the position update yields the
autonomous (time-independent) field below for full states
$z=(x,m,v)\in U:=\mathbb{R}^{d}\times\mathbb{R}^{d}\times(0,\infty)^{d}$ with $x\in V$:

$$f_{\lambda}(x,m,v)=\bigl(-m/(\varepsilon+\sqrt{v})-\lambda x,a(\nabla F(x)-m),b(S(x)-v)\bigr).$$

[...]

An equilibrium is a state $e\in U$ satisfying $f_{\lambda}(e)=0$.
```

> [!notation]
> - $\Phi$ — the AdamW state field, as above. The source writes it `f_\lambda` for the weight decay $\lambda$; the wiki's `f` is the function a model computes and `\varphi` is the activation function, so the field carries a different letter here.
> - $z = (x, m, v)$ — the full state: position, first-moment estimate and second-moment estimate.
> - $v$ — the second-moment estimate: the running average of the entrywise squared sampled gradient, as in [[Adam]].
> - $U$ — the state space: positions in $\mathbb{R}^d$ with strictly positive second moments.
> - $\Psi$ — the second-moment map: it sends a parameter to the expectation of the entrywise squared sampled gradient there. The source writes it `S`; the wiki's `S` is the training sample and `Sigma` the covariance of the inputs, so the map carries a different letter here.
> - $\varepsilon$ — the numerical constant in the denominator of the adaptive step, as in [[Adam]].
> - $a$ — the limit of the memory rate of the first-moment estimate; the source writes the second limit `b`, and the wiki's `b` is the bias vector of a layer, so the second limit is named in words here.

## Remarks

- The field is what remains of the update when the step size goes to zero with the memory rates proportional to it ([[AdamW is run with a fixed small step size and an independent draw at every step]]): the bias-correction transient drops out and the moment updates average to the two right-hand sides above.
- The source's residence and convergence results are about this field and its equilibria: the stochastic full state tracks the deterministic dynamics $\dot z = \Phi(z)$ over long windows, and which equilibrium it settles at is decided by the deterministic dynamics, not by the samples ([[wang2026residence]], Theorem 2).
- With zero decay the field is that of Adam in the same limit; the decay term $-\lambda x$ in the position equation is what shifts the equilibrium away from a critical point of the loss.