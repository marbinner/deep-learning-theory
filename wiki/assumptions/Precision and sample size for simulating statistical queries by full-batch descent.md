---
type: assumption
summary: "The full-batch gradient precision is one sixteenth of the statistical query tolerance and the sample size times its square exceeds a constant times the queries logarithm and failure term."
axis: [algorithm, regime]
source: "[[abbe2021power]]"
locator: "Theorem 3d"
review: draft
---

Let a statistical query method make $k$ queries of tolerance $\tau>0$. The full-batch gradient precision is

$$\rho=\frac{\tau}{16},$$

and the sample size $n$, the number of queries $k$, the precision $\rho$ and the allowed additive error $\delta>0$ satisfy

$$n\rho^{2}>C\bigl(k\log(1/\rho)+\log(1/\delta)\bigr)$$

for some constant $C$ independent of the other quantities.

```quote
There exists a constant $C$ such that for all $\delta>0$, for all $k,\tau,r$, it holds for $m,\rho$ such that $\rho=\tau/16$, $m\rho^{2}>C(k\log(1/\rho)+\log(1/\delta))$ that

$${\mathsf{fbGD}}(T^{\prime}=2k,{\bm{\rho}},{\bm{m}},p^{\prime}=r+2T,r^{\prime}=r)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{SQ}}(k,\tau,r)\,.$$
```

> [!notation]
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision, with $\rho=2^{-b}$ for $b$ bits.
> - $\tau$ — the tolerance of a statistical query: the largest error of an answer.
> - $C$ — a constant independent of the other quantities.
> - $\delta$ — the additive error allowed in the risk of the simulated method.

## Remarks

- The source writes the sample size as `m`; this note writes $n$.
- This is the condition under which [[abbe2021power]] Theorem 3d simulates a statistical query method by full-batch gradient descent.
