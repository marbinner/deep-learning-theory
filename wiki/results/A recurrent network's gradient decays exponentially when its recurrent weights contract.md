---
type: result
summary: The largest absolute eigenvalue of the recurrent weight matrix below the inverse of the activation's derivative bound makes the gradient's long-term components vanish; the proof bounds the operator norm.
rigor: proved
kind: proposition
provenance: published
source: "[[pascanu2013difficulty]]"
locator: "Section 2.1, Eqs. (5) to (7)"
assumes: ["[[Recurrent network (definition)]]", "[[Bounded derivative of the activation]]", "[[Additive per-step objective]]"]
independent-of: [data, target, initialization, algorithm, regime]
architectures: ["[[Recurrent networks]]"]
about: ["[[Vanishing and exploding gradients]]"]
review: draft
---

Let a [[recurrent network (definition)|recurrent network]] have an activation $\varphi$ whose derivative is bounded by $\gamma$ in absolute value, and let its training objective be [[additive per-step objective|additive over the steps]]. For a step $k$ and a later step $\tau$, the Jacobian of the state at $\tau$ with respect to the state at $k$ is the product of the Jacobians of the steps between them,

$$\frac{\partial h_\tau}{\partial h_k} = \prod_{i=k+1}^{\tau} \frac{\partial h_i}{\partial h_{i-1}}.$$

The source states the sufficient condition with the largest absolute eigenvalue of the recurrent weight matrix: if it is below $1/\gamma$, the long-term components of the gradient go to zero exponentially. The proof given there bounds the operator norm of the matrix, and establishes the result under the stronger condition $\lVert A \rVert < 1/\gamma$: with $\rho = \gamma \lVert A \rVert < 1$ the norm of this Jacobian is at most $\rho^{\tau-k}$ for every $\tau > k$. Consequently the temporal component of the gradient of the loss at step $\tau$ that enters at step $k$ is at most $\rho^{\tau-k}$ times the product of the norm of the derivative of the loss at $\tau$ and the norm of the immediate derivative of the state at $k$ with respect to the parameter, so the long-term components go to zero exponentially as the lag $\tau - k$ grows.

> [!notation]
> - $\rho$ — the contraction factor of one step of the recurrence: $\gamma \lVert A \rVert$.

```quote
We first prove that it is sufficient for $\lambda_{1}<\frac{1}{\gamma}$, where $\lambda_{1}$ is the absolute value of the largest eigenvalue of the recurrent weight matrix $\mathbf{W}_{rec}$, for the vanishing gradient problem to occur. [...] The Jacobian matrix $\frac{\partial\mathbf{x}_{k+1}}{\partial\mathbf{x}_{k}}$ is given by $\mathbf{W}_{rec}^{T}{diag}(\sigma^{\prime}(\mathbf{x}_{k}))$. The 2-norm of this Jacobian is bounded by the product of the norms of the two matrices (see equation (6)). [...] As $\eta<1$, it follows that, according to equation (7), long term contributions (for which $t-k$ is large) go to 0 exponentially fast with $t-k$.
```

## Proof

In the source, Section 2.1. The Jacobian of one step is the diagonal matrix of activation derivatives times the recurrent weight matrix, so its norm is at most $\gamma \lVert A \rVert = \rho$. The proof as written needs this operator norm to be below one, which is the stated eigenvalue condition when the matrix is normal; for a non-normal matrix it is the stronger condition. The Jacobian between two steps is a product of such matrices, and the norm of a product is at most the product of the norms, which gives $\rho^{\tau-k}$ by induction. The temporal component of the gradient carries this factor and the immediate derivative at the earlier step, so it is bounded by the derivative of the loss at the later step times that immediate derivative and $\rho^{\tau-k}$ (Eqs. (6) and (7) of the source).

## Remarks

- The source writes the recurrence as `x_t = W_rec σ(x_{t-1}) + W_in u_t + b`, with the activation applied before the recurrent matrix; this note uses the equivalent form of the [[Recurrent network (definition)|definition]], with the activation applied after the sum. The Jacobian of one step is then $\operatorname{diag}(\varphi') A$ instead of `W^T diag(σ')`, and its norm has the same bound.
- The source states the sufficient condition with the largest absolute eigenvalue of its recurrent matrix, and proves it by bounding the operator norm. The two are equal when the recurrent matrix is normal; for a non-normal matrix the operator norm is the larger of the two, and the condition in the statement above is the one the proof establishes.
- The source also states the converse as a necessary condition for exploding gradients: if the long-term components grow, the largest eigenvalue must exceed the reciprocal of that bound. The linear case is proved in the appendix by a power-iteration argument that assumes the recurrent matrix is diagonalizable; the nonlinear case is argued by inverting the proof above.
- The statement is about the size of the gradient, not about what training finds. A gradient that vanishes can still be nonzero, and the source does not claim that its condition is necessary for learning a long dependency.
