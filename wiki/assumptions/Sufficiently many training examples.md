---
type: assumption
aliases: [Sample size above a bound, Large sample size]
summary: The number of training examples is finite and exceeds a bound that the result gives.
axis: regime
source: "[[cao2021understanding]]"
locator: "Theorem 4.2"
review: draft
---

The number $n$ of training examples is finite and large: it exceeds a bound that a result under this condition states, in such quantities as the inverse of the accuracy that is asked for and the inverse of a gap between eigenvalues.

```quote
For any $\epsilon,\delta>0$ and integer $k$, if $n\geq\widetilde{\Omega}(\epsilon^{-2}\cdot\max\{(\lambda_{r_{k}}-\lambda_{r_{k}+1})^{-2},M^{4}r_{k}^{2}\})$, $m\geq\widetilde{\Omega}(\mathrm{poly}(T,\lambda_{r_{k}}^{-1},\epsilon^{-1}))$, then with probability at least $1-\delta$, Algorithm 1 with $\eta=\widetilde{\mathcal{O}}(m^{-1}\theta^{-2})$, $\theta=\widetilde{\mathcal{O}}(\epsilon)$ satisfies
```

## Remarks

The condition is on a finite sample. A limit in which the number of examples grows together with another size is a condition of its own, such as [[Proportional asymptotics]].
