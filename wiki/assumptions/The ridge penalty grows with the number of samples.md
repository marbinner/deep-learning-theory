---
type: assumption
summary: The ridge penalty is proportional to the number of samples per input dimension, with a fixed factor, so it does not vanish in the high-dimensional limit.
axis: objective
source: "[[xue2024final]]"
locator: "Theorem 3.1"
review: draft
---

The second layer of the network is fitted by ridge regression with the penalty

$$\lambda = \frac{n}{d}\,\lambda_0 ,$$

where $n$ is the sample size, $d$ the input dimension and $\lambda_0 > 0$ a fixed factor. With the sample size growing without bound relative to the input dimension, the penalty grows with the sample size and does not vanish in the limit.

```quote
For a 2-layer linear network with $p$ hidden neurons and a random first layer, consider learning the second layer by ridge regression with regularizer $\lambda$ on $n$ training examples with feature dimension $d$, and label noise with variance $\sigma$. Let $\lambda=\frac{n}{d}\lambda_{0}$ and $\sigma^{2}=\frac{n}{d}\kappa$ for some fixed $\lambda_{0}$ and $\kappa$.
```

> [!notation]
> - $\lambda_0$ — the fixed factor by which the ridge penalty is proportional to the number of samples per input dimension.

## Remarks

- This is not [[Ridge penalty on the weights]]: that note fixes the strength of the penalty as the dimension grows, whereas here the strength grows with $n/d$.
- The paper also varies the penalty at fixed $n/d$ in its experiments, and larger $\ell_2$ regularization makes the final ascent more pronounced (Section 3.1, Figure 3).
