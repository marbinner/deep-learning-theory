---
type: assumption
summary: On each ball around a training input, the quotient model is affine with gradient equal to its input gradient at the training input.
axis: architecture
source: "[[miyagawa2026symmetry]]"
locator: "Section 5"
review: draft
---

On each neighborhood of radius $r$ around a training input $x_i$, the quotient model is affine with gradient equal to its input gradient at $x_i$. The source notes that this holds in the two-layer ReLU case when the activation pattern is stable on those neighborhoods.

> [!notation]
> - $r$ — the radius of the ball around a training input; the source writes it `\varepsilon`.

```quote
Finally, assume that on each neighborhood $B(x_{i},\varepsilon)$, the quotient model is affine with gradient $\nabla_{x}\bar{f}_{[\theta_{\star}]}(x_{i})$. This holds, for example, in the two-layer ReLU case if the activation pattern is stable in those neighborhoods.
```
