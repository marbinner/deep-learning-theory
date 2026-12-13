---
type: assumption
summary: The inputs of a task are drawn independently and uniformly at random from the unit interval.
axis: data
source: "[[anato2026softmax]]"
locator: "Section 3.3"
implies: ["[[Inputs with a density bounded above and below on the cube]]"]
review: draft
---

The inputs of each task are drawn independently and uniformly at random from the unit interval $[0,1]$, so every subinterval of the same length carries the same probability.

> [!notation]
> - $\mu_{X}$ — the design distribution of the inputs of a task, uniform on $[0,1]$: the distribution each input is drawn from.
> - $\mu_{\min}$, $\mu_{\max}$ — the positive lower and upper bounds of the density of the inputs; for the uniform design both bounds are one.
> - $C^{2}$ — the class of twice continuously differentiable functions on the interval.

```quote
Under uniform design, Proposition 3.5 shows that clipped affine-in-response rules are rate-suboptimal in the minimax sense throughout the heterogeneous regime $1\leq p<2$ with $s>1/p-1/2$.
```

## Remarks

- The uniform design is the density condition of [[Inputs on the unit interval with a smooth design density]] with the constant density: the same bounds $0<\mu_{\min}\leq\mu_{X}\leq\mu_{\max}$ hold with $\mu_{\min}=\mu_{\max}=1$, and the density is trivially in $C^{2}([0,1])$. Every setup that meets this condition meets [[Inputs with a density bounded above and below on the cube]].
- The source states this condition in the statement of Proposition 3.5, the lower bound for the clipped affine-in-response rules of [[Clipped affine-in-response rules are rate-suboptimal in heterogeneous in-context regression]], and the simulation of Section 5 draws its covariates uniformly.