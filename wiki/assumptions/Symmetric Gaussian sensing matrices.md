---
type: assumption
summary: The sensing matrices are symmetric with independent standard Gaussian entries on and above the diagonal.
axis: data
source: "[[eftekhari2020limitations]]"
locator: "Example 1.1"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

In [[Matrix factorization regression|matrix sensing]], the measurement matrices $A_1, \dots, A_k \in \mathbb{R}^{D \times D}$ are symmetric, and the entries on and above the diagonal of each $A_i$ are independent standard Gaussian random variables with mean zero and variance one; the entries below the diagonal are determined by symmetry. The measurements are $v_i = \langle A_i, Z^\star \rangle$.

```quote
For every $i\leq m=4\cdot\mathrm{rank}(X^{\natural})d$, we then populate the upper triangular entries of a symmetric matrix $A_{i}\in\mathbb{R}^{d\times d}$ with independent Gaussian random variables that have zero mean and unit variance. In this way, we obtain a sensing operator $\mathcal{A}:\mathbb{R}^{d\times d}\rightarrow\mathbb{R}^{m}$ that maps $X$ to $[\langle A_{1},X\rangle,\cdots,\langle A_{m},X\rangle]^{\top}$.
```

> [!notation]
> - $A_i$ — the $i$-th symmetric measurement matrix.

## Remarks

- The source writes the side length as `d`, the number of measurements as `m`, and the target as `X^{\natural}`; this note uses $D$, $k$ and $Z^\star$.
- This differs from [[Gaussian sensing matrices]], which draws every entry independently and does not require the measurement matrices to be symmetric.
- The source keeps the same sensing operator $\mathcal{A}$ fixed across the initializations compared in its Example 1.1.
