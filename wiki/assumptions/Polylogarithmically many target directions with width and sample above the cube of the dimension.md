---
type: assumption
summary: "The number of target directions lies between about the square and the cube of the logarithm of the input dimension, and the width and the sample size are at least of the order of the cube of the dimension."
axis: regime
source: "[[zhou2026learning]]"
locator: "Theorem 3.1, Section 3"
review: draft
---

The number $r$ of directions of the target satisfies $\log^2 d < r / \log^2 r$ and $r \log^2 r < \log^3 d$. The width $m$ is at least $d^3$ and at most a polynomial in $d$, and the sample size $n$ is of order $d^{3+c}$ for a small constant $c > 0$.

```quote
Our results hold for any $\log^{2}d<r/\log^{2}r<r\log^{2}r<\log^{3}d$, and require width $d^{3}\leq m\leq\mathrm{poly}(d)$ and sample size $n\geq d^{3+c}$. The required exact degree on $d$ is only needed for the coupling section in Appendix F.
```

> [!notation]
> - $r$ — the number of directions of the target.
> - $c$ — a small positive constant.
