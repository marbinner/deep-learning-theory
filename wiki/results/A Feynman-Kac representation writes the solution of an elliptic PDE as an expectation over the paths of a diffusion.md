---
type: result
summary: Under Lipschitz coefficients, a bounded regular domain and uniform ellipticity, the solution of a linear elliptic PDE with Dirichlet data equals the expectation of a functional of the diffusion at its exit time.
rigor: proved
kind: theorem
provenance: published
source: "[[billaudfriess2019stochastic]]"
locator: "Theorem 2.1"
about: ["[[Approximation of solutions of partial differential equations]]"]
review: draft
---

Let $D$ be a bounded open connected domain in $\mathbb{R}^d$, and let $u$ solve the linear second-order elliptic partial differential equation with Dirichlet boundary condition

$$\mathcal{A}(u)(x) = \nu(x) \quad \text{for } x \in D, \qquad u(x) = \beta(x) \quad \text{for } x \in \partial D,$$

where $\mathcal{A}(u) = -\mathcal{L}(u) + \kappa u$ and $\mathcal{L}$ is the infinitesimal generator of the [[Ito diffusion|Itô diffusion]]

$$\mathrm{d}u_t^{x} = a(u_t^{x})\,\mathrm{d}t + g(u_t^{x})\,\mathrm{d}Z_t, \qquad u_0^{x} = x \in \overline{D},$$

driven by a $d$-dimensional [[Standard Brownian motion]] $Z$, with drift $a$ and diffusion coefficient $g$. Suppose that the following hold, the hypotheses $(H1)$–$(H4)$ of the source: $(H1)$ the domain $D$ is regular in the sense that the first exit time $\tau^{x}$ of $D$ for the process $u^{x}$ satisfies $\mathbb{P}(\tau^{x} = 0) = 1$ for every $x \in \partial D$; $(H2)$ the drift $a$ and the diffusion coefficient $g$ are Lipschitz functions; $(H3)$ the boundary data $\beta$ is continuous on $\partial D$ and the source term $\nu$ and the potential $\kappa \ge 0$ are Hölder continuous on $\overline{D}$; $(H4)$ the diffusion is uniformly elliptic: there is $c > 0$ with

$$\sum_{i,j=1}^{d}\big(g(x)g(x)^{\top}\big)_{ij}\xi_i\xi_j \ge c\sum_{i=1}^{d}\xi_i^2 \qquad \text{for all } \xi \in \mathbb{R}^d, \; x \in \overline{D}.$$

Then the problem has a unique solution in $\mathcal{C}(\overline{D}) \cap \mathcal{C}^2(D)$, and it admits the **Feynman–Kac representation**

$$u(x) = \mathbb{E}\big[F(u, u^{x})\big] \qquad \text{for all } x \in \overline{D},$$

where $\tau^{x}$ is the first exit time of $D$ for the process $u^{x}$ and

$$F(u, u^{x}) = u(u^{x}_{\tau^{x}})\exp\Big(-\int_{0}^{\tau^{x}} \kappa(u_t^{x})\,\mathrm{d}t\Big) + \int_{0}^{\tau^{x}} \nu(u_t^{x})\exp\Big(-\int_{0}^{t} \kappa(u_s^{x})\,\mathrm{d}s\Big)\,\mathrm{d}t,$$

with $u(u^{x}_{\tau^{x}}) = \beta(u^{x}_{\tau^{x}})$ on the boundary.

> [!notation]
> - $u^{x}$ — the state process of the diffusion started at the point $x$: an [[Ito diffusion|Itô diffusion]] with drift $a$ and diffusion coefficient $g$, the forward process of the wiki; the source writes `X^x`.
> - $a$ — the drift of the diffusion that the elliptic equation is associated with, a Lipschitz vector-valued function; the source writes `b`.
> - $g$ — the diffusion coefficient of the diffusion, a map from the state to $\mathbb{R}^{d \times d}$; the source writes `sigma`.
> - $\beta$ — the Dirichlet boundary data of the elliptic equation, continuous on the boundary; the source writes `f`.
> - $\nu$ — the source term of the elliptic equation inside the domain, a Hölder continuous function on the closure; the source writes `g`.
> - $\kappa$ — the potential of the elliptic operator, a non-negative Hölder continuous function on the closure; the source writes `k`.
> - $\mathcal{A}$ — the elliptic operator of the equation, $\mathcal{A}(u) = -\mathcal{L}(u) + \kappa u$, the generator of the diffusion with the potential added.
> - $\mathcal{C}$ — the space of continuous functions, and $\mathcal{C}^2$ the space of twice continuously differentiable ones, on the closure of the domain and inside it.
> - $\overline{D}$ — the closure of the domain $D$: the domain together with its boundary.
> - $D$ — the bounded open connected domain in $\mathbb{R}^d$ on which the elliptic equation is stated; the source writes `D`.
> - $\tau^{x}$ — the first exit time of the domain for the diffusion started at $x$.
> - $F$ — the functional of the diffusion path that the representation takes the expectation of: the boundary value at the exit time, discounted by the potential, plus the integral of the source along the path, likewise discounted.
> - $c$ — the ellipticity constant: the largest number such that the quadratic form of $g g^{\top}$ is at least $c$ times the Euclidean one, at every point of the closure.
> - $\xi$ — a vector of $\mathbb{R}^d$ at which the ellipticity of $g g^{\top}$ is tested.
> - $s$ — a time variable inside an integral of the representation.

```quote
The following theorem recalls the Feynman-Kac formula [...] that provides a probabilistic representation of $u({{x}})$, the solution of (1) evaluated at ${{x}}\in\overline{{\mathcal{D}}}$. [...] $(H{2})$ $b,\sigma$ are Lipschitz functions, $(H{3})$ $f$ is continuous on $\partial{\mathcal{D}}$, $g$ and $k\geq 0$ are Hölder-continuous functions on $\overline{{\mathcal{D}}}$, [...] $(H{4})$ (uniform ellipticity assumption) there exists $c>0$ such that [...] Then, there exists a unique solution of (1) in ${\mathcal{C}}\left(\overline{{\mathcal{D}}}\right)\cap{\mathcal{C}}^{2}\left({\mathcal{D}}\right)$, which satisfies for all ${{x}}\in\overline{{\mathcal{D}}}$

$$\begin{split}u({{x}})&=\mathbb{E}\left[F(u,{{X}}^{{{x}}})\right]\\ \end{split}$$
```

## Proof

The source states the theorem as a recall of the Feynman–Kac formula, citing [11, Theorem 2.4] and [12, Theorem 2.4] and the references therein (Section 2.1). The proof is the standard one: [[Ito's formula]] applied to $u(u_t^{x})$ with the generator $\mathcal{L}$, the optional stopping theorem at the exit time $\tau^{x}$, and the boundary condition; the regularity hypothesis $(H1)$ on the domain is what makes the exit time almost surely finite from the boundary, and the exterior cone condition $(H5)$, added later in the paper, implies it together with $(H4)$ (Remark after Eq. (7) and the paragraph before $(H5)$).

## Remarks

- The source writes the domain `D`, the process `X^x`, the drift `b`, the boundary data `f`, the source term `g`, the diffusion coefficient `sigma`, the potential `k` and the ellipticity constant `c`; the statement above keeps the domain and the constant, and renames the rest, each because the source's letter has one meaning elsewhere in the wiki: the drift is $a$, the diffusion coefficient is $g$, the boundary data is $\beta$ and the source term is $\nu$.
- The hypotheses $(H1)$–$(H4)$ are the ones of Theorem 2.1 as printed; the paper adds $(H5)$, the exterior cone condition, in the paragraph after Eq. (7), and says that with $(H4)$ it implies $(H1)$, so that $(H2)$–$(H5)$ could replace $(H1)$–$(H4)$. The statement above keeps $(H1)$ as printed in the theorem.
- The representation is for a linear elliptic equation with Dirichlet data. The nonlinear parabolic equations of [[A semilinear parabolic PDE has a backward stochastic differential representation]] are outside its scope; the two representations are the linear and the nonlinear Feynman–Kac formulas of the same diffusion.
- The representation turns the value of the solution at one point into an expectation, which a Monte Carlo method can estimate by simulating paths of the diffusion; the error of that estimate and its cost are what [[The Monte Carlo error of a Feynman-Kac expectation falls with the square root of the number of paths]] states.