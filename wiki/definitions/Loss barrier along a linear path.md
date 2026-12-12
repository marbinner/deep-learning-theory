---
type: definition
kind: quantity
summary: The largest excess of the loss along the straight line between two parameter vectors over the linear interpolation of the two endpoint losses.
source: "[[entezari2022role]]"
locator: "Equation (1)"
review: draft
---

Let $\mathcal{L}$ be a loss on the parameters, and let $\theta$ and $\theta'$ be two parameter vectors. The **loss barrier along the linear path** between them is

$$\mathrm{Bar}(\theta, \theta') = \sup_{\tau \in [0,1]} \Bigl[ \mathcal{L}\bigl((1-\tau)\theta + \tau\theta'\bigr) - \bigl((1-\tau)\mathcal{L}(\theta) + \tau\mathcal{L}(\theta')\bigr) \Bigr],$$

the largest amount by which the loss along the segment rises above the linear interpolation of the losses at its two ends. It is zero when the loss is convex along the segment, and positive when the segment crosses a ridge between the two endpoints.

```quote
Let $f_{\theta}(\cdot)$ be a function presented by a neural network with parameter vector $\theta$ that includes all parameters and $\mathcal{L}(\theta)$ be the any given loss (e.g., train or test error) of $f_{\theta}(\cdot)$. Let $\mathcal{E}_{\alpha}(\theta_{1},\theta_{2})=\mathcal{L}(\alpha\theta_{1}+(1-\alpha)\theta_{2})$, for $\alpha\in[0,1]$ be the loss of the network created by linearly interpolating between parameters of two networks $f_{\theta_{1}}(\cdot)$ and $f_{\theta_{2}}(\cdot)$. The loss barrier $B(\theta_{1},\theta_{2})$ along the linear path between $\theta_{1}$ and $\theta_{2}$ is defined as the highest difference between the loss occurred when linearly connecting two points $\theta_{1},\theta_{2}$ and linear interpolation of the loss values at each of them:
```

> [!notation]
> - $\mathrm{Bar}$ — the loss barrier along the linear path between two parameter vectors.
> - $\tau$ — the position along the linear interpolation, from $0$ at the first network to $1$ at the second.

## Remarks

- The source writes the segment as `\alpha\theta_1 + (1-\alpha)\theta_2`, so its `\alpha` runs from the second point to the first; this note writes $(1-\tau)\theta + \tau\theta'$, so $\tau = 0$ is $\theta$ and $\tau = 1$ is $\theta'$.
- [[ainsworth2023git]] subtracts the mean $\tfrac{1}{2}(\mathcal{L}(\theta) + \mathcal{L}(\theta'))$ instead of the linear interpolation of the two endpoint losses. The two definitions agree when the endpoint losses are equal, which is the case in the experiments that report a barrier, and the source says its definition assigns no barrier to a loss that changes linearly between the endpoints.
- The barrier depends on the loss. A theorem that bounds the difference between two functions at every input bounds the barrier for every loss that is Lipschitz in the prediction, and a statement that reports a barrier names the loss it measured.
