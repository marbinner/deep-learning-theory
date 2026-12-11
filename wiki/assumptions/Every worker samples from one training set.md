---
type: assumption
aliases: [Homogeneous data across workers]
summary: Every worker of a local SGD run draws each stochastic gradient from the same training set, so each worker's objective is the global objective.
axis: data
implies: ["[[Bounded gradient dissimilarity at the optimum]]"]
source: "[[stich2019local]]"
locator: "Section 2, Eq. (4)"
review: draft
---

All $J$ workers draw each of their stochastic gradients uniformly at random from the same training set of $n$ examples. The local objective of every worker is therefore the training objective $\mathcal{L}$ itself, and the only difference between the gradients that two workers compute at one step is the example that each draws.

```quote
The algorithm local SGD (depicted in Algorithm 1) generates in parallel $K$ sequences $\{\mathbf{x}_{t}^{k}\}_{t=0}^{T}$ of iterates, $k\in[K]$. [...] where indices $i_{t}^{k}\sim_{\rm u.a.r.}[n]$ and $\{\eta_{t}\}_{t\geq 0}$ denotes a sequence of stepsizes.
```

> [!notation]
> - $J$ — the number of workers.

## Remarks

- The source writes the number of workers as `K` and the index of the sampled example as `i^k_t`; the wiki writes $J$, because $K$ is a kernel here, and states the sampling in words.
- The condition is on the data, not on the algorithm: it says that the workers have no local objective of their own. Its negation, that each worker has its own data distribution, is the setting of [[woodworth2020minibatch]], where the workers' local objectives may differ arbitrarily.
- Under this condition the local objectives coincide, so a measure of their disagreement at the optimum, such as the one of [[Bounded gradient dissimilarity at the optimum]], is zero.
