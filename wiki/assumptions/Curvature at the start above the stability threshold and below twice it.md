---
type: assumption
summary: "On the input of largest size the learning rate times the curvature at the start lies between two and four, so that some steps make a small output grow and no step raises the curvature."
axis: initialization
source: "[[gess2026large]]"
locator: "Theorem 1, Eq. (1.6) of version 1"
models: ["[[Two-layer network]]"]
review: draft
---

Let $\kappa_0$ be the curvature of the loss at the start, for a network with one output on [[Scalar inputs with labels zero|scalar inputs]] $x_i$ the tangent kernel at the input 1. The learning rate $\eta$ and the start satisfy

$$2<\eta\,\kappa_0\max_ix_i^2<4 .$$

```quote
Let $\varphi$ be the linear activation $\varphi(w)=w$, and consider the range $$\lambda^{\rm MB}_{\rm crit}:=\frac{2}{\eta s_{\star}^{2}}<\lambda_{0}<\frac{4}{\eta s_{\star}^{2}}=:\lambda^{\rm MB}_{\rm max};\qquad s_{\star}:=\max_{i}|s_{i}|.$$
```

> [!notation]
> - $\kappa_0$ — the curvature at the start.

## Remarks

- Below the range every step on every example shrinks a small output, and the loss does not spike. Above it a step on the largest input can raise the curvature.
- The source writes the curvature as `λ_0`, the inputs as `s_i` and the largest input as `s_⋆`.
