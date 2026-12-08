---
type: result
summary: For a one-hidden-layer network trained on the population square loss, the mean-field gradient flow reaches the target if it converges, and the finite-width fluctuations are of order one over the square root of the width.
rigor: heuristic
provenance: published
source: "[[rotskoff2022trainability]]"
locator: "Propositions 3.5, 3.7 and 3.9"
uses: ["[[Mean-field limit (definition)]]"]
review: draft
---

Consider a one-hidden-layer network

$$f_m(x)=\frac{1}{m}\sum_{j=1}^{m}c_j\,\hat\varphi(x;z_j) ,$$

with parameters $\theta_j=(c_j,z_j)$, where $c_j\in\mathbb{R}$ is the output weight and $z_j$ lies in a feature space $\mathcal{Z}$. Train it by gradient flow on the population square loss

$$\mathcal{L}[f]=\frac{1}{2}\,\mathbb{E}_{(x,y)\sim\mathcal{D}}\bigl[(y-f(x))^2\bigr] .$$

Assume that the input space $\mathcal{X}$ and the feature space $\mathcal{Z}$ are compact smooth manifolds, that $\hat\varphi$ is continuously differentiable in $z$, and that the unit is discriminating: if $\int_{\mathcal{X}}g(x)\hat\varphi(x;z)\,\mathcal{D}(\mathrm{d}x)=0$ for all $z\in\mathcal{Z}$, then $g=0$ almost everywhere. Assume that the target $f^\star$ is representable,

$$f^\star(x)=\int_{\mathcal{Z}}\hat\varphi(x;z)\,\gamma(\mathrm{d}z)$$

for a finite signed measure $\gamma$. Let the initial parameter distribution $\rho_0$ satisfy Assumption 3.1 of the source: its support contains a smooth manifold separating the regions where $c>c_0$ and $c<-c_0$ for some $c_0>0$, the signed measure $\int c\,\rho_0(\mathrm{d}c,\cdot)$ has finite total variation, and $\int \mathrm{e}^{\varsigma c}\,\rho_0(\mathrm{d}c,\mathrm{d}z)$ is finite for every $\varsigma\in\mathbb{R}$.

If the empirical distribution of the parameters converges to a distribution $\rho_t$, and $\rho_t$ converges to $\rho_\infty$ as $t\to\infty$, then the limiting function

$$f_t(x)=\int_{\mathbb{R}\times\mathcal{Z}}c\,\hat\varphi(x;z)\,\rho_t(\mathrm{d}c,\mathrm{d}z)$$

converges to $f^\star(x)$ for almost every $x$. The fluctuations of the empirical distribution around $\rho_t$ are of order $m^{-1/2}$; under the conditions of the source they become of order $1/m$ at long times.

> [!notation]
> - $c_j$ — the output weight of neuron $j$.
> - $z_j$ — the feature vector of neuron $j$.
> - $\mathcal{Z}$ — the feature space of one unit.
> - $\hat\varphi(x;z)$ — the output of one unit with feature vector $z$ on input $x$.
> - $\gamma$ — the finite signed measure that represents the target.
> - $c_0$ — a positive constant that sets the separated regions of the output weight.
> - $\varsigma$ — a real parameter in the moment generating function.
> - $g$ — a square-integrable function on the input space.
> - $\rho_\infty$ — the limit distribution of the flow.

## Derivation

In the source, Sections 3.1 to 3.5. The authors derive a nonlinear Liouville equation for the empirical distribution, pass to the Wasserstein gradient flow, and show that a convergent limit is a minimizer of the limiting loss. The central limit theorem expands the empirical distribution around the limit, and its long-time behaviour shows that the fluctuations shrink to order $1/m$.

## Remarks

The derivation is formal: the authors write that they are confident that rigorous proofs are achievable, but they do not give them. The global convergence statement assumes that the limiting distribution converges.

The source writes the width as `n`, the target as `f`, and the limiting function as `f_t`. This note uses $m$ for the width and $f^\star$ for the target. The source's parameter space is `D`; this note writes the parameter as $(c,z)$ with $z\in\mathcal{Z}$.