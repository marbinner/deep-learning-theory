---
type: definition
kind: procedure
aliases: [General first order method, GFOM]
summary: "An iteration that multiplies by a data matrix and by its transpose in turn and applies a function of the whole past to every coordinate in between."
axis: algorithm
source: "[[dandi2026rigorous]]"
locator: "Definition 1.1, Section 1.1"
review: draft
---

Let $X \in \mathbb{R}^{n \times d}$ be the data matrix and $\theta^\star \in \mathbb{R}^d$ a planted vector with projections $z^\star = X\theta^\star$. From a start $v_0 \in \mathbb{R}^d$, a **general first-order method** computes at each step $t = 1, 2, \dots$

$$z_t = X v_{t-1}, \qquad a_t = F_t(z^\star, z_1, \dots, z_t; \xi_1, \dots, \xi_t), \qquad h_t = X^\top a_t, \qquad v_t = G_t(h_1, \dots, h_t; v_0, \zeta_1, \dots, \zeta_t) .$$

The functions $F_t$ and $G_t$ act on each coordinate separately. They may use every earlier vector and external noise. Gradient descent on a [[Generalized linear model]] is the case in which $z_t$ holds the predictions, $a_t$ the derivatives of the loss, $h_t$ the gradient and $v_t = v_{t-1} - \eta h_t$ the weights.

```quote
The GFOM orbit is the iteration
[...]
In our notation, we will often write $\bm{u}^{t}=F_{t}(\bm{b}^{*},\bm{b}^{1},\dots,\bm{b}^{t})$ and $\bm{v}^{t}=G_{t}(\bm{h}^{1},\dots,\bm{h}^{t}),$ making the dependence on $\bm{w},\tilde{\bm{w}}$ and $\bm{v}^{0}$ implicit.
```

> [!notation]
> - $\theta^\star$ — the planted vector, on whose projections the labels depend.
> - $z_t$ — the projections of the $n$ inputs on the iterate at step $t$; $z^\star$ holds the projections on the planted vector.
> - $a_t$ — the vector of $n$ numbers that the method computes from the projections, such as the derivatives of the loss.
> - $h_t$ — the product of the transposed data matrix with $a_t$, such as the gradient.
> - $v_t$ — the iterate at step $t$, such as the weights.
> - $F_t$, $G_t$ — the functions applied to every coordinate, on the side of the examples and on the side of the weights.
> - $\xi_t$ — external noise with one entry for each example.
> - $\zeta_t$ — external noise with one entry for each weight.

## Remarks

- The source credits the class to earlier work and names gradient descent, approximate message passing and power iteration as members (Section 1.2).
- The labels are part of $F_t$: a label $y_i$ is a function of the projection $z^\star_i$ and of noise.
- The source writes the projections as `b^t`, the coordinate-wise images as `u^t` and `v^t`, the noise as `w^t` and `w̃^t`, and the number of rows as `N`.
