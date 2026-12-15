---
type: assumption
aliases: [The gradient is not concentrated on a few coordinates]
summary: The gradient is uniform across the coordinates — more than a fraction $1-\varepsilon$ of them are not approximately 0 — the clipped gradient keeps a fixed fraction of its norm, and its norm is large relative to the clipping threshold.
axis: algorithm
source: "[[pan2023toward]]"
locator: "Theorem 2, Appendix A, before the statement"
review: draft
---

Let the training objective $\mathcal{L}$ have a gradient that is some sort of “uniform”, as the source says: more than a fraction $1-\varepsilon$ of the coordinates are not 0 or approximately 0, so the gradient is not concentrated on a small set of coordinates. With $g_t$ the gradient or the stochastic gradient at the point $\theta_t$ of step $t$, there are constants $C_1 > 0$ and $C_2 > 0$ such that the part of the gradient that survives clipping keeps a fixed fraction of its norm,

$$\lVert g_t \rVert \ge C_1 \, \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert , \qquad C_2 \, \lVert g_t \rVert \ge \sqrt{p}\, c_t ,$$

where $p$ is the number of parameters and $c_t$ the clipping threshold of step $t$. The first inequality says the clipped gradient is not much shorter than the gradient itself; the second says the gradient is large compared with the threshold, so that the part of the gradient that survives clipping is comparable to $\sqrt{p}\,c_t$ and not a vanishing piece of it.

```quote
Finally, we will need an additional assumption that the gradient is some sort of “uniform”, that it could not be too imbalanced, such that more than $(1-\varepsilon)$-fraction of the coordinates are 0 or approximately 0. [...] The clipped part is not too large, that is $\|g_{t}\|_{2}\geq C_{1}\|\nabla f(x_{t})\|_{2}$ for some constant $C_{1}>0$. [...] So we assume that $C_{2}\|g_{t}\|_{2}\geq\sqrt{d}c_{t}$ for some constant $C_{2}$.
```

> [!notation]
> - $\varepsilon$ — the fraction of coordinates that is removed and, in the gradient condition, the fraction that may be approximately zero.
> - $C_1$ — the constant of the first inequality: the clipped gradient keeps at least a $C_1$ fraction of the norm of the true gradient; the source writes it `$C_{1}$`.
> - $C_2$ — the constant of the second inequality: the gradient is at least $\sqrt{p}\,c_t / C_2$ in norm; the source writes it `$C_{2}$`.
> - $g_t$ — the gradient of the training objective at the parameters of step $t$, or the stochastic gradient on the batch of step $t$, as [[Gradient clipping (definition)]] declares $g_t$.
> - $c_t$ — the clipping threshold of step $t$, the largest norm of the clipped gradient of that step: the threshold $c$ of [[Gradient clipping (definition)]] with the step as a subscript, the notation's rule for a subscript that is an index.

## Remarks

- The source writes the objective `f`, the parameters `x`, the gradient `g` and the clipping threshold `c`; this note writes the objective $\mathcal{L}$ and the parameters $\theta$, keeps $g_t$ and writes the clipping threshold $c_t$ of step $t$ as [[Gradient clipping (definition)]] declares them, and writes the number of parameters $p$, which the source writes `d`, as [[Notation for data and models]] declares $p$.
- The source motivates the condition by an adversarial edge case: if the whole gradient sat on the clipped coordinates, the clipped part could be zero and the update would vanish, so the condition rules out gradients that adversarially concentrate on the clipped coordinates.
- The source states the condition for the algorithms of its Theorem 2, which clip the largest gradient coordinates; it is a condition on the algorithm and on the gradient at the iterates, and the source says the properties it assumes are transformer-specific (Appendix A).
- This is not the same as [[The Hessian falls to a small norm after removing a small fraction of the coordinates]], which restricts the objective; the two conditions are assumed together in the source's theorem.
