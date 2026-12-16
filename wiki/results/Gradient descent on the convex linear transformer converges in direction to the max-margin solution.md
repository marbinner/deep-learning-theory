---
type: result
summary: For the convex linear transformer, gradient descent with a sufficiently small constant step converges in direction to the max-margin solution when the margin constraints are feasible.
rigor: proved
kind: theorem
provenance: published
source: "[[frei2024trained]]"
locator: "Theorem 3.2"
assumes: ["[[Class-conditional Gaussian mixture in-context classification]]", "[[Convex linear transformer for in-context classification]]", "[[Logistic or exponential loss on the query label]]", "[[Gradient descent with a constant step on the convex linear transformer]]"]
independent-of: [initialization, regime]
models: ["[[Linear attention model]]", "[[Gaussian mixture classification]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Under [[Class-conditional Gaussian mixture in-context classification]], [[Convex linear transformer for in-context classification]], [[Logistic or exponential loss on the query label]] and [[Gradient descent with a constant step on the convex linear transformer]], if there exists a matrix satisfying the margin constraints in Eq. (3.3), then for a sufficiently small constant step size the gradient-descent iterates of the transformer's training objective converge in direction to the maximum-margin solution of Eq. (3.3).

```quote
Note that $\widehat{y}(E;W)$ is homogeneous in $W$ (linear in $\mathrm{vec}(W)$) and so by [Sou+18] we know that gradient descent has an implicit bias towards maximum-margin solutions, as we recall in the following theorem:

#### Theorem 3.2 ( [ Sou+18 ] ) .

Define the $\ell_{2}$-max margin solution as

$$W_{\mathsf{MM}}:=\mathop{\mathrm{argmin}}\left\{\|U\|_{F}^{2}:\left(\nicefrac{{1}}{{N}}\textstyle\sum_{i=1}^{N}y_{\tau,i}x_{\tau,i}\right)^{\top}Uy_{\tau,N+1}x_{\tau,N+1}\geq 1,\,\forall\tau=1,\dots,B\right\}.$$

(3.3)

If there exists $U$ which satisfies the constraints in (3.3), then provided $\alpha$ is sufficiently small, then $W(t)$ converges in direction to $W_{\mathsf{MM}}$, i.e. for some constant $c>0$ we have $\nicefrac{{W_{t}}}{\|W_{t}\|}}\to cW_{\mathsf{MM}}$.
```

## Proof

The source states Theorem 3.2 as its recall of the implicit-bias result of [Sou+18]: the prediction is homogeneous in the parameter matrix, so gradient descent with a sufficiently small step converges in direction to the maximum-margin solution whenever the margin constraints are feasible (Section 3.2).

## Remarks

- Convergence is in direction, not in norm, and requires the feasible-margin condition and a sufficiently small constant step.
