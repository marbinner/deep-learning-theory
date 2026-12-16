---
type: assumption
summary: The precision κ is at least E_{2,1} L log(m), the regime where the minimax error of a fixed-point ReLU network saturates as precision grows.
axis: regime
source: "[[ou2024three]]"
locator: "Theorem 5.1, item 3"
review: draft
---

There are absolute constants $D_{2}, E_{2,1}, E_{2,2}>0$ with $E_{2,2}\log m/L < E_{2,1}L\log m$ such that for positive integers $m,L,\kappa$ with $m,L\ge D_{2}$, the **over-quantization regime** is

$$\kappa\in\Bigl[E_{2,1}L\log m,\; \infty\Bigr).$$

The source writes the width as $W$ and the precision as $b$; here they are $m$ and $\kappa$.

```quote
In the over-quantization regime, i.e., $b\in[E_{2,1}L\log(W),\infty)$, we have [...] and hence resides in a band between two constants (w.r.t. $b$).
```

> [!notation]
> - $\kappa$ — the number of binary digits after the binary point of the fixed-point grid, called the precision; the source writes it `b`.
> - $D_{2}$ — the lower bound on width and depth above which the regime classification holds; the source writes it `D_2`.
> - $E_{2,1}$ — the constant of the lower boundary of the over-quantization regime; the source writes it `E_{2,1}`.
> - $E_{2,2}$ — the constant of the boundary between under- and proper-quantization; the source writes it `E_{2,2}`.

## Remarks

- In this regime increasing the precision of the weights beyond $O(L\log m)$ bits does not improve the minimax error rate; the error is limited by the network's capacity (the VC-dimension bound), not by precision.
- The source's lower bound in this regime is a constant times $(m^2 L^2(\log m+\log L))^{-1}$ and its upper bound is a constant times $(m^2 L^2\log m)^{-1}$.
