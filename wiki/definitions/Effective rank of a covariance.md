---
type: definition
kind: quantity
summary: Two ratios of the eigenvalue tail of a covariance that measure how many directions it effectively uses.
source: "[[bartlett2020benign]]"
locator: "Definition 3"
models: ["[[Linear regression]]"]
review: draft
---

Let $\Sigma$ be a covariance with eigenvalues $\nu_1 \ge \nu_2 \ge \cdots \ge 0$, and suppose that $\sum_{i>k}\nu_i < \infty$ and $\nu_{k+1} > 0$. The **effective ranks** of the tail after the first $k$ directions are

$$r_k(\Sigma) = \frac{\sum_{i>k}\nu_i}{\nu_{k+1}}, \qquad s_k(\Sigma) = \frac{\left(\sum_{i>k}\nu_i\right)^2}{\sum_{i>k}\nu_i^2}.$$

```quote
For the covariance operator $\Sigma$, define $\lambda_{i}=\mu_{i}(\Sigma)$ for $i=1,2,\ldots$. If $\sum_{i=1}^{\infty}\lambda_{i}<\infty$ and $\lambda_{k+1}>0$ for $k\geq 0$, define [...] $\displaystyle r_{k}(\Sigma)$ $\displaystyle=\frac{\sum_{i>k}\lambda_{i}}{\lambda_{k+1}},$ $\displaystyle R_{k}(\Sigma)$ $\displaystyle=\frac{\left(\sum_{i>k}\lambda_{i}\right)^{2}}{\sum_{i>k}\lambda_{i}^{2}}.$
```

> [!notation]
> - $\nu_i$ — the $i$-th largest eigenvalue of the covariance $\Sigma$.
> - $r_k$ — the effective rank of the tail: the total variance in the tail divided by its largest eigenvalue.
> - $s_k$ — the second effective rank of the tail: the square of the tail's total variance divided by the sum of the squared tail eigenvalues.

## Remarks

- In Definition 3 of [[bartlett2020benign]] the eigenvalues are written `\lambda_i`, the first effective rank `r_k` and the second `R_k`. This note writes $\nu_i$ and $s_k$, because $R$ is the risk in this wiki.
- The two ranks satisfy $r_k^2 = r_k(\Sigma^2)\,s_k(\Sigma)$ and $r_k \le s_k \le r_k^2$ (Lemma 5 of the source).
- When all non-zero eigenvalues of $\Sigma$ are equal, $r_0(\Sigma) = s_0(\Sigma) = \operatorname{rank}(\Sigma)$.
