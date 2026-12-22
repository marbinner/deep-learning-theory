---
type: assumption
summary: Every weight and bias of a ReLU network is different from zero at initialization, as for a draw from a distribution with a density.
axis: initialization
source: "[[marcotte2026intrinsic]]"
locator: "Corollary 3.3"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

No entry of the initial parameter vector $\theta_0 \in \mathbb{R}^p$ of a ReLU network is zero: $\theta_{0,k} \ne 0$ for $k = 1, \dots, p$.

```quote
For a general DAG ReLU network (resp. for an MLP with at least two neurons per layer), every element $\theta$ of the set $(\mathbb{R}\setminus\{0\})^{D}$ (resp. of the set $\Theta$ of Theorem 3.2) admits an open neighborhood $U$ in this set on which the intrinsic recoverability property
```

## Remarks

- For a multilayer perceptron with at least two units in every layer, the input and the output layer included, the source allows one zero entry (its Theorem 3.2).
- Biases that start at zero, the usual choice in practice, do not meet the condition as stated.
