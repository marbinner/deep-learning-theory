---
type: definition
kind: property
summary: The property that the training loss is non-increasing along the straight line from the initial parameters to the trained parameters.
aliases: [MLI property]
source: "[[lucas2021analyzing]]"
locator: "Section 3, Eq. (1)"
review: draft
---

Let $\theta_0$ be the parameters at initialization, $\theta_T$ the parameters at convergence, and set

$$\theta_\alpha = \theta_0 + \alpha(\theta_T - \theta_0), \qquad \alpha \in [0,1] .$$

A network satisfies **monotonic linear interpolation** if its training loss $\mathcal{L}$ is non-increasing along this line: for all $\alpha_1, \alpha_2 \in [0,1]$ with $\alpha_1 < \alpha_2$,

$$\mathcal{L}(\theta_{\alpha_1}) \ge \mathcal{L}(\theta_{\alpha_2}) .$$

```quote
The Monotonic Linear Interpolation (MLI) property states that when a network is randomly initialized and then trained to convergence, the linear path connecting the initialization and converged solution is monotonically decreasing in the training loss.
```

> [!notation]
> - $T$ — the end of training.
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.

## Remarks

- The source writes the path as $\theta_\alpha = \theta_0 + \alpha(\theta_T - \theta_0)$ and the condition as $\mathcal{L}(\theta_{\alpha_1}) \ge \mathcal{L}(\theta_{\alpha_2})$ for $\alpha_1 < \alpha_2$ (Definition 1 and Eq. (1)). Goodfellow et al. introduced the same linear-path experiment before the property was named ([[goodfellow2014qualitatively]], Section 2).
- The loss is measured on the training set; the source notes that the same qualitative behaviour holds on held-out data, while the source reports that it did not find a clear relationship between the MLI property and the generalization ability of the network ([[lucas2021analyzing]], Section 4 and Appendix C.1).
- A quantitative relaxation is [[Delta-monotonicity]], which allows the loss to rise by a positive amount.
