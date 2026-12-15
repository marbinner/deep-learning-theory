---
type: assumption
summary: The filters of the two-layer convolutional network start from Gaussian entries with a standard deviation that the source chooses within explicit bounds, and the second layer stays fixed.
axis: initialization
source: "[[cao2022benign]]"
locator: "Section 3"
review: draft
---

Each entry of the filters $W_{+1}$ and $W_{-1}$ of the two-layer convolutional network is sampled from $\mathcal{N}(0, \sigma_0^2)$, with the standard deviation $\sigma_0$ chosen within the bounds of [[Condition on the dimension, sample size, width, step size and initialization scale of a two-patch convolutional model|Condition 4.2 of the source]]. The second layer of the network is fixed at $+1/m$ and $-1/m$ and is not trained.

```quote
We consider gradient descent starting from Gaussian initialization, where each entry of $\mathbf{W}_{+1}$ and $\mathbf{W}_{-1}$ is sampled from a Gaussian distribution $N(0,\sigma_{0}^{2})$, and $\sigma_{0}^{2}$ is the variance.
```

> [!notation]
> - $\sigma_0$ — the standard deviation of the Gaussian initialization of the filters; the source writes it `\sigma_{0}`.

## Remarks

- This is the initialization of [[cao2022benign]] Section 3; its theorems hold under it together with the joint condition on the dimension, the sample size, the width, the step size and the initialization scale. Condition 4.2 bounds the standard deviation $\sigma_0$, not its square.
- The source writes the filters in bold; this wiki writes them upright.