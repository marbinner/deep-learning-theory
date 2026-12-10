---
type: result
summary: On the one-sample linear network of the source, trained by full-batch gradient descent on the squared loss, the top kernel eigenvalue falls and the loss converges for learning rates between two and four over the initial curvature.
rigor: proved
kind: theorem
provenance: published
source: "[[lewkowycz2020large]]"
locator: "Section 2.1, equations (6) and (7)"
assumes: ["[[Two-layer linear network (definition)]]", "[[Squared loss]]", "[[Gaussian initialization]]", "[[Learning rate above the initial stability threshold]]", "[[Gradient descent (definition)]]"]
independent-of: ["data", "target"]
about: ["[[Catapult mechanism]]"]
models: ["[[Two-layer network]]"]
review: draft
---

The network has one hidden layer of $n$ linear units with no bias and no activation: the output on the single training input $x = 1$ with label $y = 0$ is $f = n^{-1/2} v^\top u$, with $u, v \in \mathbb{R}^{n}$ the weights of the two layers. The loss is half the squared error, written $L = f^2/2$ in the source and quoted as `L` there, and training is full-batch [[Gradient descent (definition)|gradient descent]] at fixed step size $\eta$ on the [[Squared loss|squared loss]]. Every weight is initialized from the standard normal distribution ([[Gaussian initialization]]), so both $f^2$ and the top kernel eigenvalue $\lambda$ are of order one in width. Let $\lambda_0$ be the eigenvalue at initialization. Then:

> [!notation]
> - $v$ — the output layer weights of the model, a vector in $\mathbb{R}^{n}$.
> - $u$ — the hidden layer weights of the model, a vector in $\mathbb{R}^{n}$.

- The update equations are exact, with no approximation: with $t$ the step,
$$f_{t+1} = \Bigl(1 - \eta\lambda_t + \frac{\eta^2 f_t^2}{n}\Bigr) f_t, \qquad \lambda_{t+1} = \lambda_t + \frac{\eta f_t^2}{n}\bigl(\eta\lambda_t - 4\bigr).$$
- If $\eta < 2/\lambda_0$ (the lazy phase), then $\lambda_t$ stays constant and $f_t$ converges to zero in $O(1)$ steps.
- If $2/\lambda_0 < \eta < 4/\lambda_0$ (the [[Catapult mechanism|catapult phase]]), then $|f_t|$ grows to order $\sqrt{n}$ over about $\log(n)$ steps while $\lambda_t$ first stays nearly constant and then falls; once $\lambda_t$ drops below $2/\eta$ the error shrinks and the loss converges to its global minimum. The kernel at the end of training is smaller than at initialization by an order $n^0$ amount — of order one in the source's scaling, so the reduction is by a constant factor.
- If $\eta > 4/\lambda_0$ (the divergent phase), then the loss diverges.

```quote
Next, consider the update equations in function space. [...] It is important to note that these are the exact update equations for this model, and that no higher-order terms were neglected. [...] Once the curvature drops below $2/\eta$, training converges, ultimately reaching a minimum that is flatter than those found in the lazy phase. [...] Completing the analysis of this model, when $\eta>\eta_{\rm max}$ the loss diverges because the kernel receives positive updates, accelerating the rate of growth of the function. Therefore, $\eta_{\rm max}=4/\lambda_{0}$ is the maximum learning rate of the model.
```

## Proof

In the source, from the exact update equations (6) and (7) of the model, in Section 2.1. The sign of $\eta\lambda_0 - 4$ decides the direction of the updates of $\lambda$: for $\eta < 4/\lambda_0$ they are negative once $|f_t|^2/n$ is no longer negligible, and for $\eta > 4/\lambda_0$ they are positive and accelerate the growth of $f$. The source's analysis of the finite-width term is in Section 2.1.2 and, for the model with $d$-dimensional inputs and general labels, in Appendix D.1.

## Remarks

- The source's model is the network $f(x) = n^{-1/2} v^\top u x$ of its equation (3) with $d = 1$, the single training point $x = 1$, $y = 0$, and the loss $L = f^2/2$ of its Section 2.1; the source writes the width `n`, the weights `v` and `u`, the loss `L` and the step size `η`.
- The exactness claim covers equations (6) and (7) only. The statement that $\lambda_t$ falls until $\lambda_t \lesssim 2/\eta$ and the loss then converges is the source's analysis of those equations for large but finite $n$; it takes a modified large-width limit in which the number of steps grows like $\log(n)$ (Section 2.1.2), and the source notes that at finite width the bounds are not exact because of the term with the explicit $1/n$ factor. The final kernel being smaller "by an order $n^0$ amount" is the source's scaling notation for a quantity of order one: the kernel at the end of training is smaller than at initialization by a constant factor, not by a fixed numerical amount.
- The source's Section 2.2 extends the analysis to $d$-dimensional inputs and general labels with the same three phases; there the curvature falls until $\lambda_t \lesssim 2/\eta$ along the top kernel eigenvector direction, and the same maximum learning rate $4/\lambda_0$ appears (Appendix D.1).
- The quantity $\lambda$ is the top eigenvalue of the neural tangent kernel of the model, which the source uses as a local measure of the loss curvature similar to the top eigenvalue of the Hessian (Section 2), not the Hessian eigenvalue itself. The threshold $2/\lambda_0$ is the same one as in [[Gradient descent diverges on a quadratic above the stability threshold]], which this wiki states for a quadratic objective.
- The source notes the reading of the dynamics in its simplified model: the catapult shrinks the component of the first-layer weights orthogonal to the second-layer weights and the other way round, which reduces the misalignment between the hidden activations and the backpropagated gradients (Section 5.2); the source hypothesizes this may be a feature of large learning rates in deeper networks too.
- The result says nothing about the learning rates between $4/\lambda_0$ and the maximum of a ReLU network, which the source measures empirically at about $12/\lambda_0$ (Section 3.1); that value is conjectured, not derived.
- The statement covers the objective only through the loss of the model: the [[Squared loss|squared loss]] with its factor of one half, as the source writes it.
