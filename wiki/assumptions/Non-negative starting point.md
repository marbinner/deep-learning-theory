---
type: assumption
summary: The starting point of the run is non-negative, so the expected iterate in the stochastic counterexample stays at or above zero.
axis: initialization
source: "[[reddi2018convergence]]"
locator: "Appendix C, proof of Theorem 3"
review: draft
---

The starting point of the run satisfies $x_1 \ge 0$.

```quote
Via a simple induction, we conclude that $\mathbb{E}[x_{t}]\geq x_{1}$ for all $t$. Thus, if we assume that the starting point $x_{1}\geq 0$, then $\mathbb{E}[x_{t}]\geq 0$.
```

## Remarks

- The condition restricts the initialization; it is the extra hypothesis under which the proof of [[reddi2018convergence]] turns the non-negative expected step into a positive expected suboptimality gap.
