---
type: result
summary: Near a locally strongly convex minimum, a truncated second-order diffusion expansion approximates constant-step-size SGD with weak error of order η² uniformly in the number of steps.
rigor: proved
kind: theorem
provenance: published
source: "[[feng2019uniform]]"
locator: "Section 2.2, Theorem 2"
assumes: ["[[Random losses are locally strongly convex around the minimum]]", "[[The stochastic gradient is unbiased]]", "[[The initial distribution is supported in a bounded ball]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, regime]
uses: []
shows: []
quantity: []
models: []
architectures: []
about: ["[[Stochastic differential equation approximations of SGD]]"]
review: draft
---

Let $\theta^\star=0$ be the local minimum of the objective implied by [[Random losses are locally strongly convex around the minimum]], let the random losses be $F_\xi$, and let the random gradients be unbiased as in [[The stochastic gradient is unbiased]]. Let the initial parameters lie in a ball of radius $r$ around $0$ and let the constant step size $\eta$ be sufficiently small for that ball, with $r\in(r_0,r_1]$ as in [[Random losses are locally strongly convex around the minimum]]. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] with independent draws $\xi_k$,

$$\theta_{k+1}=\theta_k-\eta\nabla_\theta F_{\xi_k}(\theta_k).$$

Let $h$ be a six-times continuously differentiable test function on the ball, let $U^k(\theta)=\mathbb{E}_\theta[h(\theta_k)]$, and let $u^1(\theta,t)=u_0(\theta,t)+\eta u_1(\theta,t)$ be the truncated formal series expansion of the solution of the backward Kolmogorov equation of the second-order stochastic modified equation, with $u^1(\theta,0)=h(\theta)$. If each random loss is seven times continuously differentiable on the ball, then there is a constant $A(h,\mathcal{L},r)>0$ independent of $k$ such that for all $k\ge0$,

$$\sup_{\lVert\theta\rVert\le r}\bigl|U^k(\theta)-u^1(\theta,k\eta)\bigr|\le A(h,\mathcal{L},r)\eta^2 .$$

```quote
Assume Assumption 1 holds, $\eta\leq\eta_{0}$ and $R\in(R_{0},R_{1}]$, for $R_{0}>0$, $R_{1}>0$ and $\eta_{0}>0$ defined as in Lemma 1.
If $f(\cdot;\xi)\in C^{7}\left(B\left(0,R\right)\right)$ and
$\varphi\in C^{6}\left(B\left(0,R\right)\right)$,
then $u^{1}=u_{0}+\eta u_{1}$ approximates the dynamics of SGD
(4) with weak second order, in the
sense that there exists a positive constant $C\left(\varphi,f,R\right)$ independent of $n$ such that

$$\displaystyle\sup_{x\in B(0,R)}|\mathbb{E}_{x}\left[\varphi\left(X_{n}\right)\right]-u^{1}(x,n\eta)|\leq C(\varphi,f,R)\eta^{2}.$$
```

> [!notation]
> - $\xi$ — the random argument of the random loss.
> - $F_\xi(\theta)$ — the random loss at parameters $\theta$ for a draw $\xi$.
> - $r$ — the radius of the ball inside which the iterates stay.
> - $r_0,r_1$ — the threshold radius and the strong-convexity radius of [[Random losses are locally strongly convex around the minimum]].
> - $\eta_0$ — the sufficiently small step-size threshold from Lemma 1 of the source.
> - $h$ — the test function.
> - $U^k(\theta)$ — the expectation of $h(\theta_k)$ for SGD started at $\theta$.
> - $u_0$, $u_1$, $u^1$ — the terms and truncation of the formal expansion of the backward Kolmogorov solution.
> - $A(h,\mathcal{L},r)$ — the constant in the weak-error bound, independent of the number of steps.

## Proof

The source proves the theorem in Section 2.2 by expanding the backward Kolmogorov equation of the second-order stochastic modified equation as a formal power series in $\eta$, bounding the derivatives of its first two coefficient functions uniformly in time by a telescoping sum, and applying the semigroup of the SGD transition operator; Theorem 1 of the source supplies the exponential decay of the coefficient functions near the local minimum.

## Remarks

- The source writes the parameters as `x`, the random loss as `f(\cdot;\xi)`, the test function as `\varphi`, the constant as `C` and the number of steps as `n`; the wiki writes $\theta$, $F_\xi$, $h$, $A$ and $k$.
- The expansion $u^1=u_0+\eta u_1$ is a truncation of a formal series, not a solution of the modified stochastic differential equation itself; the source discusses this distinction in Section 1.1 and in the remarks after Corollary 1 of Section 2.1.
- The theorem is local: the ball must satisfy the confinement radius condition of Assumption 1, and the source remarks that the diffusion approximation cannot be uniform in time over several locally strongly convex minima of a globally nonconvex objective (Remark 1, Section 2.2).
