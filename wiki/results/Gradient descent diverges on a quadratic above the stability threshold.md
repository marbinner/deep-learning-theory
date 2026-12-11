---
type: result
summary: On a quadratic objective, gradient descent diverges along any Hessian eigenvector whose eigenvalue is larger than two over the step size.
rigor: proved
kind: proposition
provenance: published
source: "[[cohen2021gradient]]"
locator: "Appendix B, Proposition 1"
assumes: ["[[Quadratic model of training (definition)]]", "[[Gradient descent (definition)]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
about: ["[[Edge of stability]]"]
models: ["[[Quadratic models of training]]"]
review: draft
---

Let the objective be the quadratic

$$\mathcal{L}(\theta)=\frac{1}{2}\theta^\top A\theta+r^\top\theta+c,$$

with $A$ symmetric, and run gradient descent $\theta_{t+1}=\theta_t-\eta\nabla_\theta\mathcal{L}(\theta_t)$ with step size $\eta>0$. Let $q$ be an eigenvector of $A$ with eigenvalue $a$. If $a>2/\eta$, then the sequence $q^\top\theta_t$ diverges.

> [!notation]
> - $A$ — the Hessian of the quadratic objective, a symmetric matrix.
> - $r$ — the linear term of the quadratic objective.
> - $c$ — the constant term of the quadratic objective.
> - $q$ — an eigenvector of $A$.
> - $a$ — the eigenvalue of $A$ corresponding to $q$.

## Proof

The coordinate along $q$ evolves as

$$q^\top\theta_{t+1}=q^\top(\theta_t-\eta(A\theta_t+r))=(1-\eta a)\,q^\top\theta_t-\eta\,q^\top r.$$

Define $\tilde{\theta}_t=q^\top\theta_t+\frac{1}{a}q^\top r$. Then $\tilde{\theta}_{t+1}=(1-\eta a)\tilde{\theta}_t$. If $a>2/\eta$ then $1-\eta a<-1$, so $|\tilde{\theta}_t|$ grows exponentially and $q^\top\theta_t$ diverges.

## Remarks

- If $A$ is positive definite, this is the threshold below which gradient descent converges along every eigenvector; above it, the objective is not $L$-smooth with $L<2/\eta$ along $q$.
- The source states the proposition for the coordinate along an eigenvector; the coordinate decomposition is in Appendix B.
