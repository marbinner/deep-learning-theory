---
type: assumption
summary: Before pretraining, the readout and first-layer weights of the two-layer linear network are independent Gaussian variables with possibly different variances.
axis: initialization
source: "[[lee2022surgical]]"
locator: "Section 3.2, Pretraining"
review: draft
---

Before source pretraining, the entries of the readout $v_0$ and the first-layer matrix $W_0$ are independent Gaussian variables: $(v_0)_j \sim \mathcal{N}(0, \sigma_v^2)$ for every readout entry and $(W_0)_{ji} \sim \mathcal{N}(0, \sigma_W^2)$ for every first-layer entry, with variances $\sigma_v^2$ and $\sigma_W^2$.

> [!notation]
> - $v$ — the readout of the network; $v_0$ is its value at initialization.

```quote
We first start with $v_{0},B_{0}$ which are initialized randomly:
${v_{0}}_{i}\sim N(0,\sigma_{v}^{2})$ and ${B_{0}}_{ij}\sim N(0,\sigma_{B}^{2})$ for all $i,j$.
```

## Remarks

- The source writes the first-layer matrix as `B_0` and its standard deviation as `\sigma_B`; this note writes $W_0$ and $\sigma_W$.
- The result that uses this condition is probabilistic over these random initial values and the target sample.
