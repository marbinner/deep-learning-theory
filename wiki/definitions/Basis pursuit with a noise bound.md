---
type: definition
kind: procedure
summary: The estimate obtained by minimizing the l1 norm of a candidate signal subject to a bound on the Euclidean norm of its measurement residual.
axis: algorithm
source: "[[candes2006stable]]"
locator: "Section 1.2, Eq. (4)"
review: draft
---

Let $X \in \mathbb{R}^{n \times d}$ be a measurement matrix, $y \in \mathbb{R}^n$ a vector of measurements, and let $\tau$ be the noise level, a bound on the measurement error. **Basis pursuit with a noise bound** is the estimator

$$\hat\theta = \arg\min_{\theta \in \mathbb{R}^d} \lVert \theta \rVert_1 \quad \text{subject to} \quad \lVert X \theta - y \rVert \le \tau .$$

The constraint set is the set of signals whose measurement residual is at most the noise level, and among them the estimator chooses one of smallest $\ell_1$ norm.

```quote
Consider nevertheless (as in [12] for example) the convex
program searching, among all signals consistent with the data $y$, for
that with minimum $\ell_{1}$-norm

$$(P_{2})\quad\quad\min~\|x\|_{\ell_{1}}\quad\text{subject to}\quad\|Ax-y\|_{\ell_{2}}\leq\epsilon.$$

(4)
```

> [!notation]
> - $\tau$ — the noise level: the bound on the Euclidean norm of the measurement error.

## Remarks

- The source writes `A` for the measurement matrix and `\epsilon` for the noise level; this note writes $X$ and $\tau$, with the normalization of [[Compressed sensing (definition)|compressed sensing]], which scales the source's matrix by $\sqrt{n}$. If the source's measurements are its matrix applied to the target and its noise bound is the source's `\epsilon`, this note's measurements and noise level are both multiplied by $\sqrt{n}$; multiplying the residual by a positive factor does not change the minimizer.
- With $\tau = 0$ the constraint is exact and the estimator is the [[Minimum l1-norm interpolator]], called `(P_1)` in the source.
- The survey writes the same program with the squared $\ell_2$ norm of the residual, `\|Ax-y\|_2^2 \le \varepsilon` in its notation, for a carefully chosen `\varepsilon`; since both sides are nonnegative, a bound on the norm and a bound on its square are the same constraint up to squaring the bound ([[kutyniok2013theory]], Section 5.1).
