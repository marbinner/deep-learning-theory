---
type: definition
kind: quantity
aliases: [Error barrier height, Instability]
summary: The largest increase in error, over the endpoints' mean error, along the straight line segment between two trained networks.
source: "[[frankle2020linear]]"
locator: "Section 2, under Linear interpolation"
about: ["[[Linear mode connectivity]]"]
review: draft
---

Let $\mathcal{E}(\theta)$ be the error, training or test, of the network with parameters $\theta \in \mathbb{R}^p$, and let $\theta_1, \theta_2 \in \mathbb{R}^p$ be the parameters of two trained networks. The **error barrier** of the segment between them is

$$h = \sup_{\alpha \in [0,1]} \mathcal{E}\bigl((1-\alpha)\,\theta_1 + \alpha\,\theta_2\bigr) \;-\; \frac{\mathcal{E}(\theta_1) + \mathcal{E}(\theta_2)}{2},$$

the largest error along the straight line segment joining $\theta_1$ and $\theta_2$, measured above the mean of the errors of the two endpoints. In [[frankle2020linear]] the same quantity is called the linear interpolation instability when $\theta_1$ and $\theta_2$ are the results of two training runs that differ only in their sample of SGD noise.

```quote
Formally, let $\mathcal{E}(W)$ be the (train or test) error of a network with weights $W$. Let $\mathcal{E}_{\alpha}(W_{1},W_{2})=\mathcal{E}(\alpha W_{1}+(1-\alpha)W_{2})$ for $\alpha\in[0,1]$ be the error of the network created by linearly interpolating between $W_{1}$ and $W_{2}$. [...] The error barrier height on the linear path between $W_{1}$ and $W_{2}$ (which is our function $f$ for instability analysis) is $\mathcal{E}_{\mathsf{sup}}(W_{1},W_{2})-\bar{\mathcal{E}}(W_{1},W_{2})$ [...]
```

> [!notation]
> - $\mathcal{E}(\theta)$ — the error, training or test, of the network with parameters $\theta$.
> - $h$ — the error barrier: the largest error along the segment between $\theta_1$ and $\theta_2$, above the mean of the two endpoint errors.
> - $\alpha$ — the position along the segment, from 0 at $\theta_1$ to 1 at $\theta_2$.

## Remarks

- The source writes the test error as `$\mathcal{E}(W)$`, the interpolated network as `$\mathcal{E}_\alpha(W_1, W_2)$` and the barrier as `$\mathcal{E}_{\mathsf{sup}}(W_1, W_2) - \bar{\mathcal{E}}(W_1, W_2)$`; they are $\mathcal{E}$, $\mathcal{E}((1-\alpha)\theta_1 + \alpha\theta_2)$ and $h$ here.
- The error may be the training error or the test error; [[frankle2020linear]] computes the instability from both, reports that the two differ for ResNet-50 and Inception-v3, and presents the test error in its main text.
- A barrier near zero, or negative, says that the segment between the two networks is a path of low error; that is what [[frankle2020linear]] takes for mode connected, and its instability analysis takes a barrier below 2% for a network stable to SGD noise.
- In a source that measures the barrier of the loss rather than of the error, $\mathcal{E}$ is the loss and the barrier is the loss barrier $\bar{\mathcal{L}}(\alpha)$ of [[The loss barrier between two forked solutions is second order in their distance]].
