---
type: definition
kind: quantity
summary: The maximum increase of the training loss over a neighbourhood of a point, normalised by one plus the loss at the point, a measure of how sharply the loss rises away from the point.
source: "[[keskar2016large]]"
locator: "Section 2.2.2"
review: draft
---

For a training objective $\mathcal{L}$ at a point $\theta$ of parameter space, a neighbourhood size $\varepsilon$ and a neighbourhood $\mathcal{C}$ of $\theta$, the **neighbourhood loss sharpness** at $\theta$ is the largest increase of the loss over the neighbourhood, normalised by one plus the loss at the point:

$$\frac{\max_{\theta' \in \mathcal{C}} \mathcal{L}(\theta') - \mathcal{L}(\theta)}{1 + \mathcal{L}(\theta)} \times 100 .$$

The neighbourhood $\mathcal{C}$ fixes what "near" means: the source takes it to be a box around the point, with a half-width along each coordinate that scales with the magnitude of that coordinate, so that the measure does not depend on the dimension or the sparsity of the problem. The factor of a hundred is a scaling the source includes in the metric.

> [!notation]
> - $\varepsilon$ — the size of the neighbourhood over which the loss is maximised.
> - $\mathcal{C}$ — the set of parameters around the point at which the sharpness is measured.

```quote
Given $x\in\mathbb{R}^{n}$, $\epsilon>0$ and $A\in\mathbb{R}^{n\times p}$, we define the $(\mathcal{C}_{\epsilon},A)$-sharpness of $f$ at $x$ as: $\displaystyle\phi_{x,f}(\epsilon,A)$ $\displaystyle:=\frac{\left(\max_{y\in\mathcal{C}_{\epsilon}}f(x+Ay)\right)-f(x)}{1+f(x)}\times 100.$ Unless specified otherwise, we use this metric for sharpness for the rest of the paper; if $A$ is not specified, it is assumed to be the identity matrix, $I_{n}$.
```

## Remarks

- This is the computable measure of [[keskar2016large]], proposed because the computation of the Hessian eigenvalues is prohibitive in deep learning applications. It is a neighbourhood quantity, not the largest Hessian eigenvalue of [[Sharpness (definition)]]; the paper notes that, for a small enough neighbourhood and the identity matrix in place of the random projection, the metric relates to the largest eigenvalue of the Hessian, and for a random projection it approximates the Ritz value of the Hessian projected onto the columns of that matrix.
- [[dinh2017sharp]] modify this definition, for a non-negative valued loss, to the maximum loss over an Euclidean ball of radius $\varepsilon$ divided by one plus the loss, defined up to a constant factor, and prove their results for that form.
- The measure depends on the neighbourhood and on the norm that defines it; [[keskar2016large]] report the metric both over the full space and over a random subspace, and in both a one-to-two order-of-magnitude difference between the small-batch and large-batch regimes.
- The definition is a property of a point and its neighbourhood, not of the function the point computes: [[dinh2017sharp]] show that a rectified-network minimum can be made arbitrarily sharp in this sense when the parametrization is also allowed to change, by rescaling its weights without changing the function it computes; within the rectified-network section the paper proves only that the full-space measure can be made high.