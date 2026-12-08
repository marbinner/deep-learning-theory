---
type: result
summary: For a homogeneous network trained with an exponential-tail loss until the training loss is small, every limit point of the normalized parameters is along a KKT point of the maximum-margin problem.
rigor: proved
kind: theorem
provenance: published
source: "[[lyu2020gradient]]"
locator: "Theorem 4.4"
assumes: ["[[Homogeneous network training conditions]]"]
uses: ["[[Homogeneous network]]", "[[Maximum-margin problem for homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$, trained on data $(x_i, y_i)$ under the [[homogeneous network training conditions]]. Then every limit point $\bar\theta$ of the normalized iterates $\{\theta_t / \lVert \theta_t \rVert : t \ge 0\}$ is along a Karush–Kuhn–Tucker point of the [[maximum-margin problem for homogeneous networks]]: there is a constant $\kappa > 0$ such that $\kappa \bar\theta$ satisfies the Karush–Kuhn–Tucker conditions of

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert^2 \quad \text{such that} \quad q_i(\theta) \ge 1 \text{ for every } i .$$

> [!notation]
> - $\bar\theta$ — a limit point of the normalized iterates $\theta_t / \lVert \theta_t \rVert$.
> - $\kappa$ — the factor by which a limit point is scaled to satisfy the constraints.

## Proof

In the source, Theorem 4.4, with Theorem A.8 for gradient flow and Theorem E.3 for gradient descent. The proof decomposes the dynamics into radial and tangential components and shows that the tangential velocity must vanish along a subsequence, whose limit satisfies the Karush–Kuhn–Tucker conditions.

## Remarks

- The result is convergence to a Karush–Kuhn–Tucker point, not in general to a global maximum-margin solution. The source explains that, without further assumptions on the network, gradient descent can fail to reach the global maximum.
- The source also proves that a smoothed normalized margin does not decrease during training and gives rates for the loss and the parameter norm. Those are separate statements from the one above.
- For ReLU networks the gradient flow result covers the non-smooth case. The discrete gradient descent theorem assumes a smooth network output.
