---
type: result
summary: The expected hitting time of a diffusion with gradient drift and positive definite noise from a nondegenerate local minimum grows exponentially in the inverse learning rate.
rigor: proved
kind: theorem
provenance: published
source: "[[hu2017diffusion]]"
locator: "Section 4.1, Theorem 2"
assumes: ["[[Nondegenerate local minimum]]", "[[The training objective is twice continuously differentiable]]", "[[The diffusion noise covariance is uniformly positive definite]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: []
shows: []
quantity: []
models: []
architectures: []
about: ["[[Escape from minima under SGD]]"]
review: draft
---

Let $\mathcal{L}$ be a twice continuously differentiable objective with a [[Nondegenerate local minimum|nondegenerate local minimum]] at the origin, and on an open neighbourhood $U$ of the origin let $Q(\theta)$ be a continuously differentiable matrix-valued function with [[The diffusion noise covariance is uniformly positive definite|uniformly positive definite $Q(\theta)Q(\theta)^\top$]]. Consider the stochastic differential equation

$$\mathrm{d}\tilde\theta_t=-\nabla_\theta\mathcal{L}(\tilde\theta_t)\,\mathrm{d}t+\sqrt{\eta}\,Q(\tilde\theta_t)\,\mathrm{d}Z_t,$$

where $Z_t$ is a standard Brownian motion in parameter space and $\eta>0$ is the small parameter. For a bounded open domain $D$ containing the origin, define the hitting time

$$T_\eta=\inf\{t>0:\tilde\theta_t\in\partial D\},$$

and let $\mathbb{E}_\theta$ denote expectation conditional on $\tilde\theta_0=\theta$. For a sufficiently small radius $\rho>0$ there is an open ball around the origin of radius $\rho$ such that for every convex open set $D$ inside this ball containing the origin there is a constant $V_D\in(0,\infty)$, depending only on $D$, with

$$\lim_{\eta\to0^+}\eta\log\mathbb{E}_\theta[T_\eta]=V_D\qquad\text{for all }\theta\in D .$$

Moreover, there exist $\rho_1\in(0,\rho)$, constants $c_1,c_2>0$ and a small step-size threshold $\eta_0>0$ such that for every $\eta\le\eta_0$,

$$c_1\le\inf_{\lVert\theta\rVert\le\rho_1}\eta\log\mathbb{E}_\theta[T_\eta]\le\sup_{\lVert\theta\rVert\le\rho_1}\eta\log\mathbb{E}_\theta[T_\eta]\le c_2 .$$

The same bounds hold with $T_\eta$ replaced by the expected number of steps $N_\eta=T_\eta/\eta$ and constants $c_3,c_4>0$ in place of $c_1,c_2$.

```quote
Theorem 2. Consider the SDE (3.14) . Suppose the matrix–valed function $S(x)\in C^1$, $F(x)\in C^2$ and $S(x)S(x)^T$ is uniformly positive definite. Then for any sufficiently small $\delta>0$ there exists an open ball $B(0,\delta)\subset U$ such that for any convex open set $D$ inside $B(0,\delta)$ containing $x=0$, there exists a constant $\bar{V}_D\in(0,\infty)$ depending only on $D$ such that the expected hitting time $T_\eta$ in (4.1) satisfies

$$\lim_{\eta\to0^+}\eta\log[\mathbb{E}_x T_\eta]=\bar{V}_D\quad\text{for all }x\in D.$$

[...]
Further, we have uniform control of the mean exit time: there exist $\delta_1\in(0,\delta)$, $C_1,C_2>0$ and $\eta_0>0$ so that whenever $\eta\le\eta_0$

$$C_1\le\inf_{x\in B(0,\delta_1)}\eta\log[\mathbb{E}_x T_\eta]\le\sup_{x\in B(0,\delta_1)}\eta\log[\mathbb{E}_x T_\eta]\le C_2.$$
```

> [!notation]
> - $Q(\theta)$ — the matrix-valued diffusion coefficient of the approximating stochastic differential equation.
> - $U$ — an open neighbourhood of the local minimum on which the diffusion is defined.
> - $\tilde\theta_t$ — the solution of the approximating stochastic differential equation.
> - $Z_t$ — a standard Brownian motion in parameter space.
> - $D$ — a bounded convex open set containing the local minimum.
> - $T_\eta$ — the first hitting time of the boundary of $D$ by $\tilde\theta_t$.
> - $N_\eta$ — the hitting time measured in units of $\eta$, equal to $T_\eta/\eta$.
> - $V_D$ — the positive constant giving the exponential rate of the expected hitting time.
> - $\rho$ — the radius of a small ball around the local minimum inside which the theorem applies.
> - $\rho_1$ — the smaller radius on which the uniform bounds hold.
> - $\eta_0$ — the small step-size threshold for the uniform bounds.
> - $c_1$ — positive lower constant in the uniform bound on the expected exit time.
> - $c_2$ — positive upper constant in the uniform bound on the expected exit time.
> - $c_3$ — positive lower constant in the uniform bound on the expected number of steps.
> - $c_4$ — positive upper constant in the uniform bound on the expected number of steps.

## Proof

The source proves the theorem in Section 4.1 by identifying the expected hitting time as the solution of an elliptic Dirichlet problem for the generator of the diffusion and applying the large-deviation asymptotics of randomly perturbed dynamical systems; the nondegenerate local minimum and the uniform positivity of the noise covariance are the hypotheses that make the rate function nondegenerate near the origin.

## Remarks

- The source writes the parameters as `x`, the objective as `F`, the diffusion coefficient as `S(x)`, the domain constants as `R`, `\delta`, `\delta_1`, `C_1,\dots,C_4` and the rate as `\bar{V}_D`; the wiki writes $\theta$, $\mathcal{L}$, $Q(\theta)$, $\rho$, $\rho_1$, $c_1,\dots,c_4$ and $V_D$.
- The theorem is about the continuous-time diffusion process with noise parameter $\eta$, not about discrete SGD. In its introduction the source warns specifically that its result is not a proof of the $O(\eta^{-1}\log\eta^{-1})$ escaping rate, the saddle-escape rate of Theorem 3, because the diffusion approximation is proved only on a fixed time interval $[0,T]$, while on $[0,\infty)$ the approximation is valid only in a weaker topology (Section 1); see [[Lifetime of a diffusion approximation to SGD]].
- The source applies the result only inside a small ball around the local minimum and requires the noise covariance to be uniformly positive definite on the domain; the theorem says nothing about a nonconvex landscape with several basins or about anisotropic noise vanishing in some directions.
