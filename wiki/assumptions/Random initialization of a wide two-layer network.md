---
type: assumption
summary: At random initialization in a wide two-layer network, the mean weight vector is zero and the weight second moment matrix is the identity.
axis: initialization
source: "[[kumar2023grokking]]"
locator: "Section 5 and Appendix Section 11.1"
review: draft
---

At random initialization in a wide two-layer network, the mean of the weight vectors is zero and their second moment matrix is the identity:

$$\frac{1}{m}\sum_{j=1}^{m} w_j = 0, \qquad \frac{1}{m}\sum_{j=1}^{m} w_j w_j^\top = I_d.$$

```quote
At initialization in a wide network, $\bar{\bm{w}}=0$ and $\bm{M}=\bm{I}$. Diagonalizing this initial NTK with respect to the Gaussian data distribution reveals that linear functions all have eigenvalue $\lambda_{\text{lin}}=D^{-1}$ while quadratic functions have eigenvalue $\lambda_{\text{quadr}}=2\epsilon D^{-2}$ (Appendix Section 11).
```

## Remarks

- The source writes the weight mean as `\bar{\bm{w}}` and the second moment matrix as `\bm{M}`, and gives the condition at initialization in a wide network (Section 5) and at infinite width under random initialization (Appendix Section 11.1).
