---
type: assumption
summary: The number of factors of a matrix product and the widths of its matrices tend to infinity together, with the sum of the reciprocals of the widths bounded, so that the product is in neither the fixed-depth nor the fixed-size regime.
axis: regime
source: "[[hanin2019products]]"
locator: "Section 1.1, Eq. (8)"
review: draft
---

A product of $d$ random matrices of widths $n_1, \dots, n_d$ is taken in the joint limit in which the number of factors $d$ and every width $n_i$ tend to infinity together, with

$$0 < \limsup_{d\to\infty}\sum_{j=1}^{d}\frac{1}{n_j(d)} < \infty$$

(the paper's Eq. (8), a condition on the limit superior of the sums); this is achieved, for instance, when all widths are equal and proportional to $d$. In this regime the logarithm of the norm of the product applied to a fixed unit vector is asymptotically Gaussian with a variance of order $d/n$.

```quote
Theorem 1 shows that the free energy $\ln(Z_{d}(\vec{u}))=\ln(||{M}^{(d)}\vec{u}||_{2}^{2})$ from (4) is Gaussian in the double scaling limit

$$d\to\infty,\qquad n_{i}=n_{i}(d)\to\infty,\qquad 0\penalty\ <\penalty\ \limsup_{d\to\infty}\sum_{j=1}^{d}\frac{1}{n_{j}(d)}\penalty\ <\penalty\ \infty,$$

achieved for instance when $n_{i}(d)$ are equal and proportional to $d.$
```

## Remarks

- The two limits do not commute: taking the width to infinity first kills the fluctuations (the log-norm converges to zero), and taking the number of factors to infinity first with fixed widths diverges; the paper shows this for $p=1$ and Gaussian entries through the chi-squared representation of Eq. (9); the joint limit is the only regime in which the log-norm has a non-trivial Gaussian limit.
- This is the regime condition of the Gaussian log-norm theorem of [[hanin2019products]]; it is a condition on how the sizes grow, not a statement about any one network.