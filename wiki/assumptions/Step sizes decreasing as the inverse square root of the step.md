---
type: assumption
summary: The learning rate at step j is one over the square root of j plus one, so it falls to zero slowly.
axis: algorithm
source: "[[ji2019implicit]]"
locator: "Theorem 4.1"
review: draft
---

At step $j$ the learning rate is

$$\eta_j = \frac{1}{\sqrt{j+1}} .$$

The step sizes therefore decrease to zero, but more slowly than $1/j$.

```quote
(General case.)
Suppose $\eta_{j}=1/\sqrt{j+1}$,
and $t\geq 5$,
and
$\displaystyle\nicefrac{{\sqrt{t}}}{{\ln(t)^{3}}}\geq\nicefrac{{n(1+R)}}{{\gamma^{2}}}$,
where $R\mathrel{\mathop{\ordinarycolon}}=\sup_{j<t}|\Pi_{S}w_{j}|=\mathcal{O}(1)$.
Then

$\displaystyle|\Pi_{S}w_{t}|=\Theta\mathinner{\left(1\right)}\quad$
$\displaystyle\textup{and}\quad\max\mathinner{\left\{|\Pi_{S}\bar{w}_{t}-\bar{v}|^{2},|\Pi_{S}\bar{w}_{t}-\bar{v}|^{2}\right\}}=\mathcal{O}\mathinner{\left(\frac{\ln(t)^{2}}{\sqrt{t}}\right)},$

and if $A_{c}$ is nonempty, then $|\Pi_{S^{\perp}}w_{t}|=\Theta(\ln(t))$, and

$\displaystyle\max\mathinner{\left\{\mathinner{\!\left\lvert\frac{w_{t}}{|w_{t}|}-\bar{u}\right\rvert}^{2},\mathinner{\!\left\lvert\frac{\bar{w}_{t}}{|\bar{w}_{t}|}-\bar{u}\right\rvert}^{2}\right\}}=\mathcal{O}\mathinner{\left(\frac{\ln n+\ln|w_{t}|}{|w_{t}|\gamma^{2}}\right)}=\mathcal{O}\mathinner{\left(\frac{\ln n+\ln\ln|t|}{\gamma^{2}\ln(t)}\right)}.$
```

## Remarks

- The source uses this schedule in the general, non-separable case of its Theorem 4.1. In the separable case it uses the constant step size $\eta_j = 1$.
- The schedule is the one that the source uses to prove its rate; the statement that assumes it states the rate.
