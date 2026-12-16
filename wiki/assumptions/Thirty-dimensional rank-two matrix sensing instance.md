---
type: assumption
summary: A symmetric matrix sensing instance of dimension thirty with a rank-two target of trace one and two hundred forty measurements, averaged over three trials.
axis: regime
source: "[[eftekhari2020limitations]]"
locator: "Example 1.1"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The numerical example of [[eftekhari2020limitations]] has side length $D = 30$, a target $Z^\star \in \mathbb{R}^{30 \times 30}$ of rank $2$ and trace $1$, and

$$k = 4 \cdot \operatorname{rank}(Z^\star) \cdot D = 240$$

measurements. Each initialization is averaged over three trials.

```quote
For $d=30$, we randomly generate $X^{\natural}\in\mathbb{R}^{d\times d}$ with $\mathrm{rank}(X^{\natural})=2$ and $\mathrm{tr}(X^{\natural})=1$.
For every $i\leq m=4\cdot\mathrm{rank}(X^{\natural})d$, we then populate the upper triangular entries of a symmetric matrix $A_{i}\in\mathbb{R}^{d\times d}$ with independent Gaussian random variables that have zero mean and unit variance. [...] Figure 1 shows the training error $\|\mathcal{A}(U_{k}U_{k}^{\top})-b\|_{2}^{2}$ and the test error $\|U_{k}U_{k}^{\top}-X^{\natural}\|_{\mathrm{F}}^{2}$ for a generic initialization $U_{0}\in\mathbb{R}^{d\times d}$ that is near the origin $(\|U_{0}\|_{\mathrm{F}}=10^{-3})$, and for two values of $\mathrm{rank}(U_{0})$, each averaged over three trials.
```

> [!notation]
> - $D$ — the side length of the matrix, $30$ in this instance.

## Remarks

- The source writes the side length as `d`, the number of measurements as `m`, and the target as `X^{\natural}`; this note uses $D$, $k$ and $Z^\star$.
- The source says the target and the sensing operator are fixed throughout the example.
