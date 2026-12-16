---
type: assumption
summary: The precision κ lies between E_{2,2} log(m)/L and E_{2,1} L log(m), the regime where the minimax error scales as the inverse memory times precision.
axis: regime
source: "[[ou2024three]]"
locator: "Theorem 5.1, item 2"
review: draft
---

There are absolute constants $D_{2}, E_{2,1}, E_{2,2}>0$ with $E_{2,2}\log m/L < E_{2,1}L\log m$ such that for positive integers $m,L,\kappa$ with $m,L\ge D_{2}$, the **proper-quantization regime** is

$$\kappa\in\Bigl[E_{2,2}\frac{\log m}{L},\; E_{2,1}L\log m\Bigr).$$

The source writes the width as $W$ and the precision as $b$; here they are $m$ and $\kappa$.

```quote
In the proper-quantization regime, i.e., $b\in[E_{2,2}\frac{\log(W)}{L},E_{2,1}L\log(W))$, we have [...] and is therefore contained in a polynomially decreasing band. Notably, by Proposition 2.10, in this regime [...] achieves memory optimality—in the sense of Definition 2.3—in the approximation of $H^{1}([0,1])$.
```

> [!notation]
> - $\kappa$ — the number of binary digits after the binary point of the fixed-point grid, called the precision; the source writes it `b`.
> - $D_{2}$ — the lower bound on width and depth above which the regime classification holds; the source writes it `D_2`.
> - $E_{2,1}$ — the constant of the upper boundary of the proper-quantization regime; the source writes it `E_{2,1}`.
> - $E_{2,2}$ — the constant of the boundary between under- and proper-quantization; the source writes it `E_{2,2}`.

## Remarks

- The source states that in this regime the class of quantized networks achieves [[Memory optimality of a family of approximants|memory optimality]] in the approximation of the 1-Lipschitz functions on the interval.
- The lower and upper bounds in this regime both scale as $(m^2 L\kappa)^{-1}$, which is the reciprocal of the number of bits of the network up to constants, as the source's Definition 2.3 compares.
