---
type: assumption
summary: "Every weight matrix of the deep linear network starts at the identity matrix of its size."
axis: initialization
source: "[[nar2018step]]"
locator: "Theorem 2"
models: ["[[Deep linear network]]"]
review: draft
---

The square weight matrices of the [[Deep linear network (definition)|deep linear network]] are initialized at the identity: every layer's weight matrix starts at the identity matrix of the layer's size.

```quote
If the weight parameters are initialized as $W_{i}[0]=I$ for all $i\in[L]$ and the step size satisfies
$$\delta\leq\min\left\{{1\over L},\ {1\over L\rho(R)^{2(L-1)/L}}\right\},$$
then each $W_{i}$ converges to $R^{1/L}$ with a linear rate.
```

## Remarks

- The source uses this initialization for symmetric positive semidefinite targets and notes that identity initialization on a deep linear network is equivalent to zero initialization of a linear residual network, citing Hardt & Ma (2016) (Remark 4).
- The source writes the identity matrix as `I`, which is also the wiki's symbol $I$ for the identity matrix.
