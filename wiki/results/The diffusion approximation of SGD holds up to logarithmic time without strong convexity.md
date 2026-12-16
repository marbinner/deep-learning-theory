---
type: result
summary: For a nonconvex objective with smooth random losses, the second-order diffusion approximation to constant-step-size SGD holds uniformly on a ball only up to a time of order the logarithm of the inverse learning rate.
rigor: proved
kind: theorem
provenance: published
source: "[[li2022uniform]]"
locator: "Section 4.2, Proposition 2"
assumes: ["[[Smooth random losses with locally uniformly bounded gradients]]", "[[The initial distribution is supported in a bounded ball]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, regime]
uses: []
shows: []
quantity: []
models: []
architectures: []
about: ["[[Stochastic differential equation approximations of SGD]]", "[[Escape from minima under SGD]]"]
review: draft
---

Let $\mathcal{L}(\theta)=\mathbb{E}_\xi[F_\xi(\theta)]$ be the expected objective, with random losses $F_\xi$ satisfying [[Smooth random losses with locally uniformly bounded gradients]], and let the initial parameters satisfy [[The initial distribution is supported in a bounded ball|a bound $\lVert\theta\rVert\le r$ for some radius $r$]]. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] with a [[Small constant learning rate|small constant learning rate]] $\eta$ and random gradients $\nabla_\theta F_{\xi_k}(\theta_k)$.

Let $\Lambda_r$ equal the [[gradient noise covariance]] on the ball of radius $2r$ and be smooth with compact support outside, and let $\tilde\theta_t$ solve the modified stochastic differential equation with covariance $\Lambda_r$ and second-order drift correction as in [[Uniform-in-time diffusion approximation of SGD under strong convexity]]. For a smooth test function $h$ and the solution $u_r(\theta,t)$ of its backward Kolmogorov equation with $u_r(\theta,0)=h(\theta)$, define $U^k(\theta)=\mathbb{E}_\theta[h(\theta_k)]$. Then there exist constants $\beta>0$ and $A(h,r)>0$, depending on $h$ and the norms of the random losses on the ball of radius $2r$, such that for all sufficiently small $\eta$,

$$\sup_{k\eta\le\beta\log(1/\eta)}\sup_{\lVert\theta\rVert\le r}\bigl|U^k(\theta)-u_r(\theta,k\eta)\bigr|\le A(h,r)\eta^2 .$$

```quote
Assume the initial point of SGD is chosen from $B(0,R)$ for some $R>0$. For any $\varphi\in C^{\infty}$, there exists $\beta>0$, $C>0$ that depends on $\varphi$ and the norms of $f(\cdot,\xi)$ in $B(0,2R)$ such that

$$\displaystyle\sup_{n\eta\leq\beta\ln(1/\eta)}\sup_{x\in B(0,R)}|U^{n}(x)-u(x,n\eta)|\leq C\eta^{2}.$$
```

> [!notation]
> - $\xi$ — the random argument of the random loss.
> - $F_\xi(\theta)$ — the random loss at parameters $\theta$ for a draw $\xi$.
> - $r$ — the radius of the ball containing the initial parameters.
> - $\Lambda_r$ — the modified covariance matrix of the approximating stochastic differential equation.
> - $\tilde\theta_t$ — the solution of the approximating stochastic differential equation.
> - $h$ — the test function.
> - $U^k(\theta)$ — the expectation of $h(\theta_k)$ for SGD started at $\theta$.
> - $u_r(\theta,t)$ — the solution of the backward Kolmogorov equation with initial value $h$.
> - $\beta$ — the coefficient of $\log(1/\eta)$ in the validity time.
> - $A(h,r)$ — the constant in the weak-error bound, independent of $\eta$.

## Proof

The source obtains the bound in Section 4.2 by repeating the proof of [[Uniform-in-time diffusion approximation of SGD under strong convexity]] without the exponential decay in time: in the nonconvex case the derivatives of the backward Kolmogorov solution are bounded only by an exponentially growing factor in time, so the accumulated error stays $O(\eta^2)$ only while the time is at most a constant times $\log(1/\eta)$.

## Remarks

- The source states Proposition 2 for an initial point in $B(0,R)$; [[The initial distribution is supported in a bounded ball]] includes a point mass as a special case. The source writes the test function as `\varphi`, the constant as `C` and the logarithm as `\ln`; the wiki writes $h$, $A$ and $\log$.
- The source explains immediately after Proposition 2 that the diffusion approximation is valid exactly up to the logarithmic time regime at which the continuous diffusion is expected to escape a saddle, so it cannot be used to justify the discrete saddle-escape guess; see [[Lifetime of a diffusion approximation to SGD]].
