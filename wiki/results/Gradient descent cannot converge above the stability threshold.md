---
type: result
summary: For a twice differentiable loss whose stationary points all have sharpness above two over the step size or a negative curvature, gradient descent reaches a stationary point only from a measure-zero set of initializations.
rigor: proved
kind: theorem
provenance: published
source: "[[ahn2022understanding]]"
locator: "Section 2, Theorem"
about: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}$ be twice continuously differentiable on a subset $V$ of the parameter domain, and let $F(\theta)=\theta-\eta\nabla_\theta\mathcal{L}(\theta)$ be one gradient descent step with step size $\eta>0$. Assume that the preimage under $F$ of every set of measure zero has measure zero, and that $1/\eta$ is not an eigenvalue of $H(\theta)$ at any stationary point $\theta$ of $\mathcal{L}$ in $V$.

Suppose that every stationary point $\theta^\star\in V$ satisfies

$$\lambda_{\min}(H(\theta^\star))<0 \quad\text{or}\quad \lambda_{\max}(H(\theta^\star))>\frac{2}{\eta}.$$

Then there is a set $E\subseteq V$ of measure zero such that, for every initialization $\theta_0\in V\setminus E$, the gradient descent iterates $\theta_t=F^t(\theta_0)$ do not converge to any stationary point of $\mathcal{L}$ in $V$.

```quote
We first formalize this intuition. [...]

Let $F({\bm{\theta}})={\bm{\theta}}-\eta\nabla f({\bm{\theta}})$ and assume that for any subset $S$ of measure zero, $F^{-1}(S)$ is of measure zero. Moreover, each stationary point ${\bm{p}}$ satisfies $\frac{1}{\eta}\not\in\lambda(\nabla^{2}f({\bm{p}}))$, where $\lambda(\nabla^{2}f({\bm{p}}))$ denotes the set of eigenvalues of the Hessian of $f$ at ${\bm{p}}$. [...]

For a given subset $\mathcal{X}$ of the domain of parameter ${\bm{\theta}}$, assume that $f$ is $C^{2}$ in $\mathcal{X}$. Suppose that for each stationary point ${\bm{p}}\in\mathcal{X}$, it holds that either $\lambda_{\min}(\nabla^{2}f({\bm{p}}))<0$ or $\lambda_{\max}(\nabla^{2}f({\bm{p}}))>\frac{2}{\eta}$. Then under Section 2, there is a measure-zero subset $\mathcal{N}$ s.t. for all initializations ${\bm{\theta}}^{0}\in\mathcal{X}\setminus\mathcal{N}$, the GD dynamics ${\bm{\theta}}^{t+1}={\bm{\theta}}^{t}-\eta\nabla f({\bm{\theta}}^{t})$ do not converge to any of the stationary points in $\mathcal{X}$.

```

> [!notation]
> - $V$ — a subset of the parameter domain on which $\mathcal{L}$ is twice continuously differentiable.
> - $F$ — the map that takes one gradient descent step.
> - $E$ — the exceptional set of initializations, of measure zero.

## Proof

The source proves it in Section 2, with the stable manifold theorem. At a stationary point $\theta^\star$ whose Hessian has an eigenvalue $\lambda$ with $|1-\eta\lambda|>1$, the Jacobian $I-\eta H(\theta^\star)$ of $F$ has an eigenvalue of absolute value greater than $1$, so $F$ has an unstable direction there and the local stable-centre set $W^{\mathrm{s}\oplus\mathrm{c}}_{\mathrm{loc}}(\theta^\star)$ around $\theta^\star$ has measure zero. The source covers the stationary points by such neighbourhoods, takes a countable subcover, and takes the union over the stationary points and over the times $t$ of the preimages under $F^t$ of those local stable-centre sets; an initialization that converges to a stationary point lies in this union, the assumption on $F$ makes each preimage measure zero, and the countable union $E$ is then of measure zero too.

## Remarks

- The theorem says that gradient descent does not settle at a stationary point when every stationary point is unstable in the stated sense; it does not say that the loss cannot decrease: the paper's own Figure 1 and Section 3 show GD still decreasing the training loss in the long run under the unstable regime.
- The statement is for almost every initialization; it excludes a measure-zero set that depends on the loss.
