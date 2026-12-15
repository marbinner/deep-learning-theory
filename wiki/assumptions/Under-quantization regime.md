---
type: assumption
summary: The precision κ lies between one bit and E_{2,2} log(m)/L, the regime where the minimax error of a fixed-point ReLU network is limited by numerical precision.
axis: regime
source: "[[ou2024three]]"
locator: "Theorem 5.1, item 1"
review: draft
---

There are absolute constants $D_{2}, E_{2,1}, E_{2,2}>0$ with $E_{2,2}\log m/L < E_{2,1}L\log m$ such that for positive integers $m,L,\kappa$ with $m,L\ge D_{2}$, the **under-quantization regime** is

$$\kappa\in\Bigl[1,\; E_{2,2}\frac{\log m}{L}\Bigr),$$

with the interval empty when $E_{2,2}\log m/L\le1$. The source writes the width as $W$ and the precision as $b$; here they are $m$ and $\kappa$.

```quote
In the under-quantization regime66 [...] We use the convention $\Bigl[1,E_{2,2}\frac{\log(W)}{L}\Bigr)=\emptyset$, if $E_{2,2}\frac{\log(W)}{L}\leq 1$, that is the under-quantization regime can be empty., i.e., $b\in[1,E_{2,2}\frac{\log(W)}{L})$, we have
```

> [!notation]
> - $\kappa$ — the number of binary digits after the binary point of the fixed-point grid, called the precision; the source writes it `b`.
> - $D_{2}$ — the lower bound on width and depth above which the regime classification holds; the source writes it `D_2`.
> - $E_{2,1}$ — the constant of the upper boundary of the proper-quantization regime; the source writes it `E_{2,1}`.
> - $E_{2,2}$ — the constant of the boundary between under- and proper-quantization; the source writes it `E_{2,2}`.

## Remarks

- The regime is a condition on the sizes and the precision together, not on the target or the architecture's activation; the source's constants are absolute.
- The source notes the under-quantization regime can be empty, for instance when the depth is large relative to the width.
