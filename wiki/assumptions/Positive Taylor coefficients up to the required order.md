---
type: assumption
summary: For the integer of the regime, the first Taylor coefficients of the kernel are positive and a later one is nonzero.
axis: architecture
source: "[[liang2020multiple]]"
locator: "Theorem 2"
uses: ["[[Inner-product kernel with positive Taylor coefficients]]"]
review: draft
---

For the integer $\iota$ of the regime $d^\iota \log d \lesssim n \lesssim d^{\iota+1}$, the Taylor coefficients $a_i$ of the kernel satisfy $a_1, \dots, a_\iota > 0$ and there is an index $\iota' \ge 2\iota+3$ with $a_{\iota'} > 0$.

```quote
#### Theorem 2 (Variance) .

Let $x\sim\mathcal{P}_{X}$, $\bm{X}\sim\mathcal{P}^{n\times d}$, and $\mathcal{P}$ be sub-Gaussian.
Consider $h\in\mathcal{C}^{\infty}(\mathbb{R})$, denote $h(t)=\sum_{i=0}^{\infty}\alpha_{i}t^{i}$ with corresponding Taylor coefficients $\{\alpha_{i}\}_{i=0}^{\infty}$. Consider $k(x,z)=h(x^{T}z/d)$ for $x,z\in\mathcal{X}$.

- (i)

Suppose that:

- •

$\alpha_{1},\cdots,\alpha_{\iota}>0$;

- •

there is $\iota^{\prime}\geq 2\iota+3$ such that $\alpha_{\iota^{\prime}}>0$.
```

> [!notation]
> - $\iota$ — a positive integer: the interval of exponents in which the dimension grows as the $\iota$-th power of the sample size.

## Remarks

- The source states this in Theorem 2, the variance bound; Theorem 1 requires the conditions of Theorems 2 and 3.
- The definition of the kernel, [[Inner-product kernel with positive Taylor coefficients]], requires only $a_i \ge 0$. This assumption is the stronger condition that the variance bound needs: the first $\iota$ coefficients must be positive, so a polynomial of degree below $\iota$ does not meet it.
