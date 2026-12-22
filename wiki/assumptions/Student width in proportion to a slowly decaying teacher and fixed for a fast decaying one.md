---
type: assumption
summary: "The input dimension grows. The width of the student is a fixed fraction or multiple of the number of teacher directions if their weights fall slower than the inverse square root of the rank, and a fixed number if they fall faster."
axis: regime
source: "[[benarous2025learning]]"
locator: "Eq. (3.3), Section 3"
review: draft
---

The input dimension $d$ goes to infinity, and the number $P$ of directions of the teacher goes to infinity with it. The weights of the directions fall as $k^{-\gamma}$.

- For $0 \le \gamma < 1/2$ the width satisfies $m/P \to \rho$ for a number $\rho \in (0, \infty)$.
- For $\gamma > 1/2$ the width $m$ is fixed.

```quote
Specifically, when $\alpha>1/2$ (i.e., light-tailed regime), the coefficients $\{\lambda_{j}\}_{j=1}^{r}$ are square-summable, making the teacher model effectively finite-dimensional. Hence only finitely many directions need to be learned to achieve small loss, and a timescale of order $\log d$ and finite-width student suffices.
```

> [!notation]
> - $P$ — the number of directions of the teacher. Here $P$ counts directions, not parameters.
> - $\gamma$ — the exponent with which the weights of the directions fall.
> - $\rho$ — the limit of the ratio of the width to the number of directions of the teacher, for $\gamma < 1/2$.

## Remarks

- In the second case the number of directions that the student learns stays fixed while the teacher grows.
- The value $\gamma = 1/2$ is not covered.
