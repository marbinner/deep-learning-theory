---
type: assumption
summary: "The training objective is a smooth function of one parameter, with finitely many non-degenerate minima separated by non-degenerate maxima, and a gradient that grows superlinearly."
axis: objective
source: "[[simsekli2019tail]]"
locator: "Section 2, paragraph on the scalar objective"
review: draft
---

The training objective is a smooth function of one real parameter, with finitely many local minima separated by non-degenerate local maxima: the second derivative is positive at every minimum and negative at every maximum. Its derivative satisfies the growth condition $\mathcal{L}'(\theta)>|\theta|^{1+c}$ for some constant $c>0$ and for all sufficiently large $|\theta|$.

```quote
Assume that $f$ is smooth with $r$ local minima $\{m_{i}\}_{i=1}^{r}$ separated by $r-1$ local maxima $\{s_{i}\}_{i=1}^{r-1}$, i.e.

$\displaystyle-\infty:=s_{0}<m_{1}<s_{1}<\dots<s_{r-1}<m_{r}<s_{r}:=\infty.$

Furthermore, assume that the local minima and maxima are not degenerate, i.e. $f^{\prime\prime}(m_{i})>0$ and $f^{\prime\prime}(s_{i})<0$ for every $i$. We also assume the objective gradient has a growth condition $f^{\prime}(w)>|w|^{1+c}$ for some constant $c>0$ and when $|w|$ is large enough.
```

> [!notation]
> - $c$ — the exponent above one in the growth condition on the derivative of the objective.

## Remarks

- The source states the condition for a one-dimensional objective $f(w)$; the note writes it in the wiki's $\mathcal{L}(\theta)$.
- It is a condition on the objective alone. The noise condition under which the metastability theorem is used is [[Gradient noise is a symmetric stable vector]].
