---
type: assumption
summary: "The sample size and the input dimension go to infinity together with their ratio fixed."
axis: regime
source: "[[malatesta2023high]]"
locator: "Section 1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The sample size and the input dimension grow together, $n, d \to \infty$ with the load

$$\omega = \frac{n}{d}$$

converging to a positive constant of order one. The number of patterns is a fixed multiple of the input dimension in the limit, so neither is negligible against the other.

```quote
It was discovered by the pioneering work by Gardner [4, 5] and Krauth and Mezard [6] that, in both binary and continuous settings, in the large $P$ and $N$ limit, with the ratio $\alpha\equiv P/N$ fixed, it exists a sharp phase transition $\alpha_{c}$ separating a satisfiable (SAT) phase $\alpha<\alpha_{c}$ where solutions to the problem exists, to an unsatisfiable (UNSAT) phase where the set of solutions is empty.
```

> [!notation]
> - $\omega$ — the load: the number of training patterns per input dimension, $\omega = n/d$. The source writes it `\alpha`.

## Remarks

- This is the regime in which the Gardner volume has a sharp transition; it fixes only which sizes grow, and says nothing about an algorithm.
- [[Samples proportional to the input dimension]] states the same limit for a training run of stochastic gradient flow, with the settings of that algorithm held fixed. This note states the limit alone, which is what a calculation about the geometry of the version space needs.