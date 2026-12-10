---
type: assumption
summary: The loss decreases like the inverse of the margin beyond a margin of one, so its tail is a power law rather than an exponential.
axis: objective
source: "[[nacson2019convergence]]"
locator: "Appendix H.1"
review: draft
---

The loss on one example, as a function of the margin $u$, is

$$\psi(u) = \begin{cases} u^{-1} & u > 1, \\ 2 - u & u \le 1 . \end{cases}$$

It is decreasing and convex, and its negative derivative decays like $u^{-2}$, a power law.

```quote
Consider optimization with a power-law tailed loss

$$\ell\left(u\right)=\begin{cases}u^{-1}&,u>1\\
2-u&,u\leq 1\end{cases},$$

with two data points $\mathbf{x}_{1}=\left(1,0\right)$ and $\mathbf{x}_{2}=\left(0,2\right)$.
```

> [!notation]
> - $u$ — the margin of one training example.
> - $\psi$ — the margin loss, a function of the margin $u$ of one example.

## Remarks

- The source writes the loss as `\ell(u)`; this page uses $\psi$ for a margin loss.
- The source states the loss in an example with two data points, which the quote includes; the two points belong to the example and not to the loss.
- This is the example with which the source shows that a power-law tail need not give the maximum-margin direction. It is one loss and one dataset, not a family.
