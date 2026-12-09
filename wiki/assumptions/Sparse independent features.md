---
type: assumption
summary: The features are independent, each is zero with a fixed probability and otherwise uniform on an interval, and each carries an importance weight in the loss.
axis: [data, objective]
source: "[[elhage2022superposition]]"
locator: "Experiment Setup and Computation in Superposition"
review: draft
---

The features are independent. Feature $i$ is zero with probability $\pi_0$ and is otherwise drawn uniformly from an interval: $[0,1]$ in the reconstruction experiments, and $[-1,1]$ in the absolute-value experiment. Feature $i$ has an importance $\iota_i$, the weight of its squared error in the loss.

> [!notation]
> - $\pi_0$ — the sparsity: the probability that a feature is zero.
> - $\iota_i$ — the importance of feature $i$: the weight of its squared error in the loss.

## Remarks

The paper writes `S` for the probability that a feature is zero; this page writes $\pi_0$ because $S$ is the training sample in this wiki's notation. Sparsity increases as $\pi_0 \to 1$, and the paper often reports the activation density $1-\pi_0$ instead.
