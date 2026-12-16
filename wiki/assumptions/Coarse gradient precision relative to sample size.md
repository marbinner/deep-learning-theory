---
type: assumption
summary: "The sample size times the squared gradient precision exceeds a constant times the number of steps and parameters times a logarithm plus a failure term."
axis: [algorithm, regime]
source: "[[abbe2021power]]"
locator: "Theorem 3c"
review: draft
---

The sample size $n$, gradient precision $\rho>0$, number of steps $T$, number of parameters $p$ and allowed additive error $\delta>0$ satisfy

$$n\rho^{2}>C\bigl(Tp\log(1/\rho)+\log(1/\delta)\bigr)$$

for some constant $C$ independent of the other quantities.

```quote
There exists a constant $C$ such that for all $\delta>0$, for all $T$, $\rho$, $m$, $p$, $r$, such that $m\rho^{2}>C(Tp\log(1/\rho)+\log(1/\delta))$, it holds that

$${\mathsf{SQ}}(k^{\prime}=Tp,\tau^{\prime}=\frac{\rho}{8},r^{\prime}=r)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{fbGD}}(T,{\bm{\rho}},{\bm{m}},p,r)\,.$$
```

> [!notation]
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision, with $\rho=2^{-b}$ for $b$ bits.
> - $T$ — the number of gradient steps.
> - $C$ — a constant independent of the other quantities.
> - $\delta$ — the additive error allowed in the risk of the simulated method.

## Remarks

- The source writes the sample size as `m`; this note writes $n$.
- This is the sample-size condition of [[abbe2021power]] Theorem 3c for simulating full-batch descent by statistical queries of tolerance $\rho/8$. The source notes in Section 6 that the threshold is polynomial in $T$ and $p$.
