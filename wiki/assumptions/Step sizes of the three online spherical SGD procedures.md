---
type: assumption
summary: "The three spherical online SGD procedures use prescribed dimension-dependent step sizes with the relative scalings fixed by the theorem."
axis: algorithm
source: "[[waber2026symmetry]]"
locator: "Eq. (6) and Theorem 3.7"
review: draft
---

Each iteration draws one fresh observation and applies one projected spherical gradient step. For a polynomial link with information exponent $p_1\ge 3$, fix $A>A_\ast$ and set
$$\eta_d=d^{-p_1/2}(\log d)^{-A};$$
for the pure quadratic link, fix $A>A_0$ and set
$$\eta_d=d^{-1}(\log d)^{-A}.$$
The three procedures use
$$\eta_d^{\mathsf{T}}=\eta_d,\qquad \eta_d^{\mathsf{U}}=\sqrt{\frac{s}{r}}\,\eta_d,\qquad \eta_d^{\mathsf{A}}=\sqrt{rs}\,\eta_d.$$

```quote
#### Theorem 3.2 (Sample complexity of weak recovery, $p\geq 3$) .

Suppose that Assumptions 1(i), 2, and 3 hold. Fix $\rho\in(0,1)$, independently of $d$. Then there exists $A_{\ast}=A_{\ast}(p,P)>0$ such that, for every fixed $A>A_{\ast}$, the following holds. Set

$$\eta_{d}=d^{-p/2}(\log d)^{-A},$$

and run the three online spherical SGD procedures (5) with step sizes

$$\eta_{d}^{\mathsf{T}}=\eta_{d},\qquad\eta_{d}^{\mathsf{U}}=\sqrt{\frac{s}{r}}\,\eta_{d},\qquad\eta_{d}^{\mathsf{A}}=\sqrt{rs}\,\eta_{d}.$$

(6)

[...]

Suppose Assumption 1(ii), 2, and 3 hold. Fix $\rho\in(0,1)$, independently of $d$. Then there exists a universal constant $A_{0}>0$ such that, for every fixed $A>A_{0}$, the following holds. Set

$$\eta_{d}=d^{-1}(\log d)^{-A},$$

(8)

and use the same relative learning-rate scaling across the three procedures as in (6). Then the sample complexities for weak subspace recovery at level $\rho$ satisfy
```

> [!notation]
> - $p_1$ — the information exponent of the link; the source writes it `p`.
> - $A$ — the logarithmic factor exponent in the reference step size.
> - $A_\ast$, $A_0$ — the thresholds on $A$ in the two theorems.
> - $s$ — the number of weights of an untied or augmented student.
> - $r$ — the number of directions in the teacher orbit.
> - $\mathsf{T}$, $\mathsf{U}$, $\mathsf{A}$ — labels of the tied, untied and augmented procedures.

## Remarks

- The theorem requires $A$ larger than a link-dependent threshold; the source states that this makes the accumulated stochastic and normalization errors negligible (Remark 3.3).
- The source calls the procedure single-pass spherical SGD with one fresh sample per iteration; augmentation uses the same fresh sample to form $r$ transformed inputs and therefore costs more per iteration.
