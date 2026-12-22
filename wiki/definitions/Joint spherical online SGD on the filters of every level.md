---
type: definition
kind: procedure
axis: algorithm
summary: Online SGD on a multiscale single-index network in which every step uses one fresh example and moves the filters of all levels at once, each projected back to the unit sphere.
source: "[[bruna2026multiscale]]"
locator: "Section 6.1, Eqs. (245) and (247)"
implies: ["[[One-pass SGD]]"]
models: ["[[Multiscale single-index model]]"]
review: draft
---

Let a network have the filters $w^{(1)}, \dots, w^{(L)}$, each a unit vector in $\mathbb{R}^s$, as in [[Student with the levels and activations of a multiscale single-index target]], and let $\ell$ be a loss on one example. **Joint spherical online SGD** draws a fresh example $(x_t, y_t)$ at every step $t$ and moves all the filters at once, with one learning rate $\eta$:

$$w^{(l)}_{t+1} = \frac{w^{(l)}_t - \eta\, g^{(l)}_t}{\lVert w^{(l)}_t - \eta\, g^{(l)}_t \rVert}, \qquad g^{(l)}_t = \bigl(I - w^{(l)}_t w^{(l)\top}_t\bigr)\, \nabla_{w^{(l)}}\, \ell\bigl(f(x_t; \theta_t), y_t\bigr), \qquad l = 1, \dots, L .$$

The matrix in front of the gradient removes its component along the filter, and the division puts the filter back on the unit sphere. No level is trained before another, and none is trained faster by a separate learning rate. After $t$ steps the procedure has used $t$ examples.

> [!notation]
> - $g^{(l)}_t$ — the gradient of the loss on the example of step $t$ with respect to the filter of level $l$, without its component along the filter.

```quote
We focus on the spherical online SGD from [9], where all parameters are trained simultaneously at the same timescale, thus avoiding ad-hoc layer-wise training strategies. [...] The online spherical SGD recursion is now defined as

$$\overline{\theta}_{j,n+1}={\tilde{\theta}}_{j,n}+\eta_{d}\widehat{F}^{\rm nl}_{j,n}({\tilde{\theta}}_{n}),\qquad{\tilde{\theta}}_{j,n+1}=\frac{\overline{\theta}_{j,n+1}}{\left\|\overline{\theta}_{j,n+1}\right\|_{2}},\qquad j=1,\ldots,K.$$ (247)
```

## Remarks

- The source states the recursion for one objective, the product of the target and the student, which it increases. That is the step above with the [[Correlation loss]]. [[dai2026multiscale]] use the same recursion with the [[Squared loss]] on two levels (their Eq. (3)).
- With one level it is [[Spherical online SGD]].
