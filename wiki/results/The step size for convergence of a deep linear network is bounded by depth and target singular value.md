---
type: result
summary: "For a deep linear network with whitened inputs and squared error, convergence by gradient descent to a global optimum requires the step size to be at most 2/(L times the largest target singular value to the power 2(L-1)/L)."
rigor: proved
kind: corollary
provenance: published
source: "[[nar2018step]]"
locator: "Corollary 1"
assumes: ["[[Deep linear network (definition)]]", "[[Whitened inputs]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Random initialization of a deep linear network]]", "[[Nonzero target matrix of a deep linear network]]"]
independent-of: ["regime"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $T$ be a nonzero target matrix estimated by a [[Deep linear network (definition)|deep linear network]] of depth $L$ on whitened inputs ([[Whitened inputs]]) with the [[Squared loss|squared error]] and trained by [[Gradient descent (definition)|gradient descent]] from a random initialization. If gradient descent converges to a global optimum, then its step size $\eta$ satisfies

$$\eta \le \frac{2}{L\,\rho(T)^{2(L-1)/L}},$$

where $\rho(T)$ is the largest singular value of $T$.

> [!notation]
> - $T$ — the nonzero target matrix of the linear map to be learned.
> - $\rho(T)$ — the largest singular value of $T$.

```quote
#### Corollary 1 .
For the minimization problem in Theorem 1, the gradient descent algorithm with random initialization can converge to a global optimum only if the step size $\delta$ satisfies
$$\delta\leq{2\over L\rho(R)^{2(L-1)/L}},$$
(4)
where $\rho(R)$ is the largest singular value of $R$.
```

## Proof

The source proves the bound in Appendix A from the necessary step-size condition of Theorem 1, which comes from Lyapunov stability of the equilibria of the gradient descent map. The source writes the step size as `δ`.

## Remarks

- The bound is a necessary condition for convergence to a global optimum, not a sufficient condition for a given initialization or a statement about whether a step size above the initial Hessian stability threshold can recover. The source notes that it is not tight for every estimation problem and gives identity initialization as the case where the bound is almost attained (Theorem 2).
- The bound is not expressed relative to the Hessian or to the threshold $2/\lambda_{\max}(H_0)$; it applies to deep linear networks rather than finite nonlinear residual networks.
- The source remarks that larger singular values of the target require smaller step sizes, and that if training converges with a large step size the estimated function must have a small Lipschitz constant (Remark 2).
