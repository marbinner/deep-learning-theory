---
type: result
summary: For a smooth homogeneous network trained by gradient descent with the exponential loss, once the training loss is small, every limit point of the normalized parameters is along a KKT point of the maximum-margin problem.
rigor: proved
kind: theorem
provenance: published
source: "[[lyu2020gradient]]"
locator: "Theorem 4.4"
assumes: ["[[Homogeneous network training conditions]]", "[[Twice continuously differentiable network output]]", "[[No explicit regularization]]", "[[Gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [data, target, initialization]
uses: ["[[Maximum-margin problem for homogeneous networks]]"]
shows: ["[[Implicit bias]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ with a [[twice continuously differentiable network output]], trained on data $(x_i, y_i)$ by [[Gradient descent (definition)|gradient descent]] with a [[small constant learning rate]], under the [[homogeneous network training conditions]]. Then every limit point $\bar\theta$ of the normalized iterates $\{\theta_t / \lVert \theta_t \rVert : t \ge 0\}$ is along a Karush–Kuhn–Tucker point of the [[maximum-margin problem for homogeneous networks]]: there is a constant $\kappa > 0$ such that $\kappa \bar\theta$ satisfies the Karush–Kuhn–Tucker conditions of

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert^2 \quad \text{such that} \quad q_i(\theta) \ge 1 \text{ for every } i .$$

> [!notation]
> - $\bar\theta$ — a limit point of the normalized iterates $\theta_t / \lVert \theta_t \rVert$.
> - $\kappa$ — the factor by which a limit point is scaled to satisfy the constraints.

```quote
Theorem 4.4 (Corollary of Theorem A.8 and E.3). For gradient flow under assumptions (A1) - (A4) or gradient descent under assumptions (S1), (A2) - (A4), (S5), any limit point $\bar{{\bm{\theta}}}$ of $\left\{\frac{{\bm{\theta}}(t)}{\|{\bm{\theta}}(t)\|_{2}}:t\geq 0\right\}$ is along the direction of a KKT point of the following constrained optimization problem (P):

$$\min\quad\frac{1}{2}\|{\bm{\theta}}\|_{2}^{2}\quad\quad\quad\text{s.t.}\quad q_{n}({\bm{\theta}})\geq 1\qquad\forall n\in[N]$$

That is, for any limit point $\bar{{\bm{\theta}}}$, there exists a scaling factor $\alpha>0$ such that $\alpha\bar{{\bm{\theta}}}$ satisfies Karush-Kuhn-Tucker (KKT) conditions of (P).
```

## Proof

In the source, Theorem 4.4, which for gradient descent is a corollary of its Theorem E.3. The proof decomposes the dynamics into radial and tangential components and shows that the tangential velocity must vanish along a subsequence, whose limit satisfies the Karush–Kuhn–Tucker conditions.

## Remarks

- The result is convergence to a Karush–Kuhn–Tucker point, not in general to a global maximum-margin solution. The source explains that, without further assumptions on the network, gradient descent can fail to reach the global maximum.
- The source also proves that a smoothed normalized margin does not decrease during training and gives rates for the loss and the parameter norm. Those are separate statements from the one above.
- The source proves the same for gradient flow under a weaker condition on the network, one that ReLU networks meet: [[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]]. The theorem for gradient descent assumes a smooth network output, which a ReLU network does not have.
- The source states the condition on the learning rate informally, as its (S5), and gives in its Appendix E.1 a bound that lets the learning rate grow as the loss falls.
- The theorem is about any training set with labels in $\{-1, 1\}$ and any starting point from which training reaches the separation threshold. The training loss is the sum of the losses alone, so there is [[no explicit regularization]].
