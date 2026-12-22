---
type: assumption
summary: The kernel is a power series in the inner product of the inputs, and each coefficient is at most a small factor times the coefficient before it.
axis: architecture
source: "[[karkada2026predicting]]"
locator: "Theorem 2"
models: ["[[Kernel ridge regression]]"]
uses: ["[[Hermite eigensystem]]"]
review: draft
---

The kernel is a function of the inner product alone,

$$K(x, x') = \sum_{k \ge 0} \frac{c_k}{k!} (x^\top x')^k, \qquad c_k \ge 0,$$

and its [[Hermite eigensystem|level coefficients]] satisfy $c_{k+1} \le \varepsilon\, c_k$ for every $k$. A result under this condition takes $\varepsilon \to 0$ at a fixed covariance of the inputs.

```quote
be a dot-product kernel with coefficients $c_{\ell}\geq 0$ such that $c_{\ell+1}\leq\epsilon\cdot c_{\ell}$ for some $\epsilon>0$.
```

> [!notation]
> - $\varepsilon$ — the bound on the ratio of two consecutive level coefficients.

## Remarks

- The Gaussian kernel of width `σ` behaves in the same way when the width is large. It is not a function of the inner product alone, but its coefficients on a sphere fall by the factor $1/$`σ²` from each degree to the next ([[karkada2026predicting]], Theorem 1).
- The Laplace kernel and the neural tangent kernel of a ReLU network do not satisfy the condition. The source treats them as kernels of this form only on inputs whose norms are nearly equal (Section 4.1).
