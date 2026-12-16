---
type: assumption
summary: "The batch size times the squared gradient precision exceeds a constant times a logarithm of the steps and parameters divided by the allowed error."
axis: [algorithm, regime]
source: "[[abbe2021power]]"
locator: "Theorem 1c"
review: draft
---

The mini-batch size $B$, gradient precision $\rho>0$, number of steps $T$, number of parameters $p$ and allowed additive error $\delta>0$ satisfy

$$B\rho^{2}>C\log(Tp/\delta)$$

for some constant $C$ independent of the other quantities.

```quote
There exists a constant $C$ such that for all $\delta>0$,
for all $T$, $\rho$, $b$, $p$, $r$, such that $b\rho^{2}>C\log(Tp/\delta)$, it holds that

$${\mathsf{SQ}}(k^{\prime}=Tp,\tau^{\prime}=\frac{\rho}{8},r^{\prime}=r)\penalty\ \preceq_{\delta}\penalty\ {\mathsf{bSGD}}(T,{\bm{\rho}},{\bm{b}},p,r)\,.$$
```

> [!notation]
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision, with $\rho=2^{-b}$ for $b$ bits.
> - $T$ — the number of gradient steps.
> - $C$ — a constant independent of the other quantities.
> - $\delta$ — the additive error allowed in the risk of the simulated method.

## Remarks

- The source writes the batch size as `b`; this note writes $B$.
- This is the coarse-precision condition under which [[abbe2021power]] bounds mini-batch descent by statistical queries (Theorem 1c), and which [[karchmer2025power]] uses to derive the random-feature collapse of distribution-free mini-batch learning (Theorem 3.3).
