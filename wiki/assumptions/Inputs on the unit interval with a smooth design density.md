---
type: assumption
summary: The inputs of a task are drawn from a design on the unit interval whose density is twice continuously differentiable and bounded above and below by positive constants.
axis: data
source: "[[anato2026softmax]]"
locator: "Section 2.1"
implies: ["[[Inputs with a density bounded above and below on the cube]]"]
review: draft
---

The inputs of each task are drawn independently from a design distribution $\mu_{X}$ on $[0,1]$ that admits a density with respect to Lebesgue measure; the density is twice continuously differentiable, $\mu_{X}\in C^{2}([0,1])$, and is bounded above and below by positive constants, $0<\mu_{\min}\leq\mu_{X}(x)\leq\mu_{\max}$ for every $x\in[0,1]$. No region of the interval carries much more or much less probability than a set of the same volume, and the density varies smoothly across the interval.

> [!notation]
> - $\mu_{X}$ — the design distribution of the inputs of a task: the distribution each input is drawn from, whose density with respect to Lebesgue measure this condition restricts. The source writes it with the subscript `X`.
> - $\mu_{\min}$, $\mu_{\max}$ — the positive lower and upper bounds of the density of the inputs on the unit interval: no point of the interval has zero or infinite density.
> - $C^{2}$ — the class of twice continuously differentiable functions on the interval; the source writes the density as an element of it.

```quote
The covariates are drawn from a design distribution $\mu_{X}$ on $[0,1]$, which we assume to admit a density, still denoted by $\mu_{X}$, with respect to Lebesgue measure. We assume that $\mu_{X}\in C^{2}([0,1])$, and there exist constants $0<\mu_{\min}\leq\mu_{\max}<\infty$ such that $0<\mu_{\min}\leq\mu_{X}(x)\leq\mu_{\max}$, for every $x\in[0,1]$.
```

## Remarks

- The interval $[0,1]$ is the cube $[0,1]^{d}$ with $d=1$, and a twice continuously differentiable density bounded above and below by positive constants meets [[Inputs with a density bounded above and below on the cube]]; the source adds the smoothness $\mu_{X}\in C^{2}([0,1])$, which the cube condition does not state. The lower bound of [[No in-context rule beats the minimax rate over Besov balls]] repeats the condition on the design at the step where it uses it (Appendix G.2).
- The smoothness of the density enters the construction of the source: the density correction of Appendix D.3 assumes bounds on the derivatives of the density, $\lVert\mu_{X}^{\prime}\rVert_{\infty}$ and $\lVert\mu_{X}^{\prime\prime}\rVert_{\infty}$, which the class $C^{2}([0,1])$ of this condition supplies.
- The uniform design on $[0,1]$ is this condition with the constant density, and is written as its own note, [[Inputs uniform on the unit interval]], because Proposition 3.5 of the source states it.