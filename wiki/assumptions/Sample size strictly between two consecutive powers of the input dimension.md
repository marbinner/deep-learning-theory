---
type: assumption
axis: regime
summary: As the input dimension grows, the sample size is much larger than one integer power of it and much smaller than the next.
source: "[[urfin2026first]]"
locator: "Section 2.3, Theorem 2.3"
review: draft
---

The input dimension $d$ and the sample size $n$ go to infinity with

$$d^{k} \ll n \ll d^{k+1}$$

for a fixed integer $k \ge 1$. The sample is large enough to resolve the polynomials of degree $k$ and too small for those of degree $k + 1$.

```quote
In the limit $d,n\to\infty$ with $d^{k}\ll n\ll d^{k+1}$ and $m=O(1)$, the spectrum of $\bm{\mathrm{G}}$ consists, besides two atoms (see Appendix D.7), of:
```

## Remarks

- [[Sample size and width between powers of the dimension and a power apart]] places a width in the same way, and keeps both sizes away from the integer powers by a margin.
- [[Sample size a power of the input dimension]] puts the sample at an integer power, where the polynomials of that degree are only partly learned.
