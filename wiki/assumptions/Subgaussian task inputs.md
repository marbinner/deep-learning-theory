---
type: assumption
summary: After whitening, the inputs of every task are subgaussian with one constant for all the tasks, and that constant sets the sample size the fast rate needs.
axis: data
source: "[[du2021fewshot]]"
locator: "Assumption 4.1"
review: draft
---

The input distribution of every task, after whitening, is subgaussian with a single constant that serves all the tasks. Whitening is the linear map that makes the input covariance the identity; the condition is that for every fixed unit vector, the projection of a whitened input onto it has a subgaussian tail with that constant, whose size does not depend on the direction. The source writes the constant `\rho`, and the sample-size condition of [[Few-shot regime with enough source samples]] is stated in its fourth power.

```quote
#### Assumption 4.1 (subgaussian input) .

There exists $\rho>0$ such that,
for all $t\in[T+1]$, the random vector $\bar{{\bm{x}}}\sim\bar{p}_{t}$ is $\rho^{2}$-subgaussian. [...] A random vector ${\bm{x}}$ is called $\rho^{2}$-subgaussian if for any fixed unit vector ${\bm{v}}$ of the same dimension, the random variable ${\bm{v}}^{\top}{\bm{x}}$ is $\rho^{2}$-subgaussian, i.e., $\operatorname{\mathbb{E}}[e^{s\cdot{\bm{v}}^{\top}({\bm{x}}-\operatorname{\mathbb{E}}[{\bm{x}}])}]\leq e^{s^{2}\rho^{2}/2}$ ($\forall s\in\mathbb{R}$).
```

## Remarks

- The source writes the whitened input distribution as `\bar{p}_t`, the whitened input as `\bar{{\bm{x}}}` and the constant as `\rho`; this note does not restate the symbol, because `\rho` is declared where the sample sizes use it, in [[Few-shot regime with enough source samples]].
- The condition is on the shape of each task's input distribution and not on its covariance, which [[Covariance dominance of the source tasks]] constrains; the two are independent, and Theorem 4.1 uses both. A Gaussian input with any covariance meets it after whitening.
- The constant enters the sample sizes as its fourth power, so a heavier-tailed input distribution, with a larger constant, needs more samples per task for the same bound.
