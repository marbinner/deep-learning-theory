---
type: result
summary: Under strong convexity and smooth confining random losses, a modified diffusion approximates constant-step-size SGD with second-order weak error uniformly in time on a bounded ball.
rigor: proved
kind: theorem
provenance: published
source: "[[li2022uniform]]"
locator: "Section 3, Theorem 1"
assumes: ["[[Strong convexity of the training objective]]", "[[Smooth random losses with locally uniformly bounded gradients]]", "[[Confining random losses]]", "[[The initial distribution is supported in a bounded ball]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, regime]
uses: []
shows: []
quantity: []
models: []
architectures: []
about: ["[[Stochastic differential equation approximations of SGD]]"]
review: draft
---

Let $\mathcal{L}(\theta)=\mathbb{E}_\xi[F_\xi(\theta)]$ be the expected objective, with $F_\xi$ a random loss indexed by a draw $\xi$. Assume the expected loss satisfies [[Strong convexity of the training objective|strong convexity]], the random losses satisfy [[Smooth random losses with locally uniformly bounded gradients]] and [[Confining random losses]], and the initial parameters have [[The initial distribution is supported in a bounded ball|law supported in a ball of radius $r$]]. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] with a [[Small constant learning rate|small constant learning rate]] $\eta$ and random gradients $\nabla_\theta F_{\xi_k}(\theta_k)$ with independent draws $\xi_k$:

$$\theta_{k+1}=\theta_k-\eta\nabla_\theta F_{\xi_k}(\theta_k).$$

Let $C(\theta)$ be the [[gradient noise covariance]] and let $\Lambda_r$ be a smooth positive semidefinite matrix-valued function that equals $C(\theta)$ for $\lVert\theta\rVert\le r$ and has compact support. Let $\tilde\theta_t$ solve the modified stochastic differential equation

$$\mathrm{d}\tilde\theta_t=-\left(\nabla_\theta\mathcal{L}(\tilde\theta_t)+\frac{\eta}{4}\nabla_\theta\lVert\nabla_\theta\mathcal{L}(\tilde\theta_t)\rVert^2\right)\mathrm{d}t+\sqrt{\eta\Lambda_r(\tilde\theta_t)}\,\mathrm{d}Z_t,$$

where $Z_t$ is a standard Brownian motion in parameter space. For a four-times continuously differentiable test function $h$ and the solution $u_r(\theta,t)$ of the backward Kolmogorov equation of this equation with $u_r(\theta,0)=h(\theta)$, define $U^k(\theta)=\mathbb{E}_\theta[h(\theta_k)]$ for SGD started at $\theta$. Then for $r$ large enough and all sufficiently small $\eta$, there is a constant $A(h,r)>0$ independent of $\eta$ such that

$$\sup_{k\ge0}\sup_{\lVert\theta\rVert\le r}\bigl|U^k(\theta)-u_r(\theta,k\eta)\bigr|<A(h,r)\eta^2 .$$

```quote
Suppose Assumption 1 holds. Then the SDE (3.2) approximates the SGD (1.2) with weak second order accuracy uniformly in time for initial distributions supported in $B(0,R)$. More precisely, for $R$ that is required in Lemma 1 and $\varphi\in C^{4}$, there exists $C=C(\varphi,R)>0$ that depends on $\varphi$ and $R$ but independent of $\eta$ such that when $\eta$ is sufficiently small (recall (1.3) for $U^{n}$)

$$\displaystyle\sup_{n\geq 0}\sup_{x\in B(0,R)}|U^{n}(x)-u(x,n\eta)|<C\eta^{2}.$$
```

> [!notation]
> - $\xi$ — the random argument of the random loss.
> - $F_\xi(\theta)$ — the random loss at parameters $\theta$ for a draw $\xi$.
> - $r$ — the radius of the ball containing the initial parameters and on which the modified covariance equals the gradient noise covariance.
> - $\Lambda_r$ — the modified covariance matrix of the approximating stochastic differential equation.
> - $\tilde\theta_t$ — the solution of the approximating stochastic differential equation.
> - $Z_t$ — a standard Brownian motion in parameter space.
> - $h$ — the test function.
> - $U^k(\theta)$ — the expectation of $h(\theta_k)$ for SGD started at $\theta$.
> - $u_r(\theta,t)$ — the solution of the backward Kolmogorov equation with initial value $h$.
> - $A(h,r)$ — the constant in the weak-error bound, independent of $\eta$.

## Proof

The source proves the bound in Section 3 by a backward-error expansion of the semigroup of the SGD transition operator and exponential decay estimates for derivatives of the solution of the backward Kolmogorov equation; the exponential decay in time is the step that makes the constant independent of the number of steps (Sections 2 and 3).

## Remarks

- The source writes the parameters as `x`, the expected loss as `f`, the noise covariance as `\Sigma`, the test function as `\varphi` and the constant as `C`; the wiki writes $\theta$, $\mathcal{L}$, $C$, $h$ and $A$.
- The approximating equation is not the plain first-order stochastic modified equation: it carries the second-order drift correction and a modified noise covariance that agrees with the gradient noise covariance only inside the ball; see [[Stochastic modified equation]].
- The theorem assumes the expected loss is strongly convex on the parameter space. The source remarks that convexity is needed only in the compact region the iterates visit, and leaves the general nonconvex case to [[The diffusion approximation of SGD holds up to logarithmic time without strong convexity]].
