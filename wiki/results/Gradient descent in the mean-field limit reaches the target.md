---
type: result
summary: For a one-hidden-layer network trained by gradient flow on the squared distance to a target function, the limiting function reaches the target if the limiting distribution converges.
rigor: heuristic
provenance: published
source: "[[rotskoff2022trainability]]"
locator: "Propositions 3.2, 3.4, 3.5, 3.7, 3.8 and 3.9, and Assumptions 2.1, 2.2, 2.4 and 3.1"
uses: ["[[Mean-field limit (definition)]]"]
review: draft
---

Consider a one-hidden-layer network

$$f_m(x)=\frac{1}{m}\sum_{j=1}^{m}c_j\,\hat\varphi(x;z_j) ,$$

with parameters $\theta_j=(c_j,z_j)$, where $c_j\in\mathbb{R}$ is the output weight and $z_j$ lies in a feature space $\mathcal{Z}$. The source has no labels and no distribution of input-label pairs: the target is a known function $f^\star$ on the input space $\mathcal{X}$, and the loss is the squared distance from it to the network,

$$\mathcal{L}[f]=\frac{1}{2}\int_{\mathcal{X}}\bigl(f^\star(x)-f(x)\bigr)^{2}\,\nu(\mathrm{d}x) ,$$

where $\nu$ is a positive measure on $\mathcal{X}$ with finite total mass. Train by the gradient flow of the source, its equations (7) and (29), on this loss.

Assume that the input space $\mathcal{X}$ and the feature space $\mathcal{Z}$ are compact Riemannian manifolds without boundary, that $\hat\varphi$ is continuously differentiable in $z$, and that the unit is discriminating: if $\int_{\mathcal{X}}g(x)\hat\varphi(x;\cdot)\,\nu(\mathrm{d}x)$ vanishes for almost every $z$ in $\mathcal{Z}$, then $g=0$ almost everywhere on $\mathcal{X}$. Assume that the target $f^\star$ is representable,

$$f^\star(x)=\int_{\mathcal{Z}}\hat\varphi(x;z)\,\gamma(\mathrm{d}z)$$

for a finite signed measure $\gamma$. Let the initial parameter distribution $\rho_0$ satisfy Assumption 3.1 of the source: its support contains a smooth manifold separating the regions where $c>c_0$ and $c<-c_0$ for some large enough $c_0>0$, the signed measure $\int c\,\rho_0(\mathrm{d}c,\cdot)$ has finite total variation, and $\int \mathrm{e}^{\varsigma c}\,\rho_0(\mathrm{d}c,\mathrm{d}z)$ is finite for every $\varsigma\in\mathbb{R}$.

Under Assumptions 2.2 and 2.4 of the source, and with the initial parameter distribution satisfying Assumption 3.1, the empirical distribution of the parameters converges as the width grows: it converges weakly to a distribution $\rho_t$ (Proposition 3.2), and the network computes $\int_{\mathcal{Z}}c\,\hat\varphi(x;z)\,\rho_t(\mathrm{d}c,\mathrm{d}z)$ in the limit (Proposition 3.5). If $\rho_t$ converges to $\rho_\infty$ as $t\to\infty$, then $\rho_\infty$ is a minimizer of the limiting loss and the limiting function

$$f_t(x)=\int_{\mathbb{R}\times\mathcal{Z}}c\,\hat\varphi(x;z)\,\rho_t(\mathrm{d}c,\mathrm{d}z)$$

converges to $f^\star(x)$ almost everywhere on $\mathcal{X}$ (Proposition 3.4, whose one hypothesis is that $\rho_t$ converges): its limit is

$$f_\infty(x)=\int_{\mathbb{R}\times\mathcal{Z}}c\,\hat\varphi(x;z)\,\rho_\infty(\mathrm{d}c,\mathrm{d}z) .$$ The fluctuations of the empirical distribution around $\rho_t$ are of order $m^{-1/2}$; under the conditions of the source they heal at long times: at times $a_n$ with $a_n/\log m\to\infty$ the mean-square error of the network of width $m$ is $O(m^{-1})$, i.e. the fluctuations become of order $1/m$ or smaller.

```quote
Proposition 3.5 (LLN & global convergence). Let $f^{(n)}_{t}$ be given by (32) with $\{\boldsymbol{\theta}_{i}(t)\}_{i=1}^{n}$ solution of (29) with initial condition drawn from $\mathbb{P}_{\text{in}}$. Then under the conditions of Proposition 3.4 we have (65) $$\lim_{n\to\infty}f^{(n)}_{t}=f_{t}\qquad\text{pointwise, \ \(\mathbb{P}_{\text{in}}\)-almost surely}$$ where $f_{t}$ solves (45) and satisfies (66) $$\lim_{t\to\infty}f_{t}=f\quad\text{a.e.\ \ in \ \ \(\Omega\)}.$$

[...]

Proposition 3.7 (CLT). Let $g^{(n)}_{t}$ be given by (81) with $\{\boldsymbol{\theta}_{i}(t)\}_{i=1}^{n}$ solution of (29) with initial conditions draw from $\mathbb{P}_{\text{in}}$ and $\mu_{t}$ solution to (43). Then, as $n\to\infty$, $g^{(n)}_{t}\to g_{t}$ in law, where $g_{t}$ is the zero mean Gaussian process whose covariance solves to (85) for the initial condition (83).

[...]

Proposition 3.9 (Fluctuations at very long times). Assume that the conditions of Proposition 3.8 hold and $\supp\hat{\mu}^{*}=\hat{D}$. Then (107) $$\forall\xi<1\quad:\quad\lim_{n\to\infty}n^{2\xi}\mathbb{E}_{\text{in}}\int_{\Omega}|f^{(n)}_{a_{n}}(\boldsymbol{x})-f(\boldsymbol{x})|^{2}\nu(d\boldsymbol{x})=0$$ if $a_{n}$ grows with $n$ and is such that $\lim_{n\to\infty}a_{n}/\log n=\infty$.
```

> [!notation]
> - $c_j$ — the output weight of neuron $j$.
> - $z_j$ — the feature vector of neuron $j$.
> - $\mathcal{Z}$ — the feature space of one unit.
> - $\hat\varphi(x;z)$ — the output of one unit with feature vector $z$ on input $x$.
> - $\gamma$ — the finite signed measure that represents the target.
> - $c_0$ — a large enough positive constant that sets the separated regions of the output weight.
> - $\varsigma$ — a real parameter in the moment generating function.
> - $g$ — a square-integrable function on the input space.
> - $\rho_\infty$ — the limit distribution of the flow.
> - $\nu$ — the positive measure on the input space that the loss averages over.
> - $a_n$ — a training time that grows with the width $m$ faster than $\log m$.
> - $\xi$ — an exponent less than one that sets the scale $m^\xi$ at which the fluctuations are measured at the time $a_n$.

## Derivation

In the source, Sections 3.1 to 3.5. The authors derive a nonlinear Liouville equation for the empirical distribution, pass to the Wasserstein gradient flow, and show that a convergent limit is a minimizer of the limiting loss. The central limit theorem expands the empirical distribution around the limit, and its long-time behaviour shows that the fluctuations shrink to order $1/m$.

## Remarks

The derivation is formal: the authors write that they are confident that rigorous proofs are achievable, but they do not give them. The global convergence statement assumes that the limiting distribution converges.

The source writes the width as `n`, the target as `f`, and the limiting function as `f_t`. This note uses $m$ for the width and $f^\star$ for the target. The source's input space is `Ω`, its feature space `D̂`, and its measure on the input space `ν`; this note writes them $\mathcal{X}$, $\mathcal{Z}$ and $\nu$. The source's parameter space is `D`; this note writes the parameter as $(c,z)$ with $z\in\mathcal{Z}$, and its distributions of parameters as $\rho_t$ and $\rho_\infty$ where the source writes `μ_t` and `μ*`.