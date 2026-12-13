---
type: assumption
summary: Training is the gradient flow of the population least-squares loss in which every layer's parameters move with the gradient multiplied by the depth, so the displacement over a fixed time interval is of order one at every depth.
axis: algorithm
source: "[[feng2026law]]"
locator: "Section 2.1, Eqs. (2) and (5)"
review: draft
---

The parameters of an [[Inverse-depth scaling of residual blocks|inverse-depth residual network]] are trained by the **rescaled gradient flow** of the population least-squares loss

$$\mathcal{L}_L = \frac{1}{2}\,\mathbb{E}_{(x,y)\sim\rho}\bigl[\,|z_{L,L} - y|^2\,\bigr]$$

with the flow of every layer multiplied by the depth,

$$\frac{\mathrm{d}}{\mathrm{d}t}\,\theta_{\ell,L}(t) = -L\,\nabla_{\theta_{\ell,L}}\,\mathcal{L}_L, \qquad \ell = 0, \dots, L-1,$$

on a fixed training-time interval $[0, T]$. The gradient of the loss with respect to one layer's parameters is of order $L^{-1}$ under the inverse-depth scaling, so the factor $L$ makes the parameters of every depth move by an order-one amount over an order-one time interval, and places networks of different depths on a common training time scale. Although the right-hand side of one layer's equation is indexed by a single layer, it depends on the parameters of all layers through the forward and adjoint states, so the layers are coupled during training even though they are independent at initialization.

```quote
The usual Euclidean gradient flow would therefore produce only an $O(L^{-1})$ parameter displacement over an $O(1)$ training-time interval. To obtain a nontrivial large-depth training dynamics, we instead consider the rescaled gradient flow [...] Although the right-hand side of (5) is indexed by a single layer $\ell$, it depends on the full parameter vector through the forward and adjoint variables. Consequently, the parameters are coupled across layers for $t>0$, even though they are independent at initialization.
```

> [!notation]
> - $T$ — the length of the training-time interval $[0, T]$ on which the source's results hold.
> - $\rho$ — the data distribution of the pair (input, label), on which the loss averages.

## Remarks

- The condition is [[Gradient flow (definition)|gradient flow]] in continuous time with a depth-dependent time scale; it is not stochastic gradient descent, and no statement is made about discrete updates or mini-batch noise (Section 5 of the source).
- The loss is the population least-squares loss under the data distribution $\rho$, not an empirical loss on a sample; the source proves well-posedness of the flow for every depth under its regularity conditions (Remark 2.4).
- The source states the continuum limit in this pairing: under the inverse-depth scaling the layerwise gradient of the loss is of order $L^{-1}$, so the usual Euclidean gradient flow would produce only an $O(L^{-1})$ parameter displacement over an $O(1)$ training-time interval, and the rescaled flow is what gives a nontrivial large-depth training dynamics (Section 2.1 of the source).