---
type: result
summary: After one first-layer gradient step of order root width, the test risk of ridge regression on the trained features is bounded by ten times a Gaussian student risk plus kernel terms.
rigor: proved
kind: theorem
provenance: published
source: "[[ba2022highdimensional]]"
locator: "Lemma 10 and Theorem 11"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Proportional growth of samples, input dimension and width]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Single-index teacher with sub-Gaussian label noise]]", "[[Smooth centered activation with nonzero linear Hermite coefficient]]", "[[First-layer gradient steps then ridge regression on an independent sample]]", "[[Bounded activation]]"]
quantity: ["[[Population risk]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

In the proportional regime, with isotropic Gaussian inputs, a single-index teacher with sub-Gaussian label noise, Gaussian initialization, a smooth centered activation that is bounded, and ridge regression on an independent sample after one first-layer gradient step of size $\eta = \Theta(\sqrt{m})$, there exist constants $C, \psi_1^\star > 0$ such that when the sample-to-dimension ratio $n/d$ exceeds $\psi_1^\star$, the population risk of the ridge estimator on the trained features is at most $10\tau^\star + C(\sqrt{\tau^\star d/n} + d/n)$ with probability $1$, provided the ridge penalty is in the range $n^{\varepsilon-1} < m^{-1}\lambda < n^{-\varepsilon}$ for some small $\varepsilon > 0$. Here $\tau^\star$ is the prediction risk of a constructed Gaussian student model, defined by the source's equation (4.3), which depends only on the activation and the teacher link. The source obtains this by first constructing second-layer coefficients that achieve risk close to $\tau^\star$ (Lemma 10).

```quote
Given Assumptions 1 and 2, and assume further that $\sigma$ is bounded. Then after one gradient step on $\boldsymbol{W}$ with $\eta=\Theta(\sqrt{N})$, there exists some second-layer coefficients $\tilde{\boldsymbol{a}}$ such that the constructed student model $\tilde{f}(\boldsymbol{x})=\frac{1}{\sqrt{N}}\tilde{\boldsymbol{a}}^{\top}\sigma(\boldsymbol{W}_{1}^{\top}\boldsymbol{x})$ achieves prediction risk “close” to $\tau^{*}$ when $\psi_{1}=n/d$ is large.
[...]
Under the same assumptions as Lemma 10, after one gradient step on $\boldsymbol{W}$ with $\eta=\Theta(\sqrt{N})$, there exist constants $C,\psi_{1}^{*}>0$ such that for any $n/d>\psi_{1}^{*}$, the ridge regression estimator (4.1) satisfies

$\displaystyle\mathcal{R}_{1}(\lambda)\leq 10\tau^{*}+C\Big(\sqrt{\tau^{*}}\cdot\sqrt{\tfrac{d}{n}}+\tfrac{d}{n}\Big),$

(4.4)

with probability $1$ as $n,d,N\to\infty$, if we choose the ridge penalty: $n^{\varepsilon-1}<N^{-1}\lambda<n^{-\varepsilon}$ for some small $\varepsilon>0$.
```

> [!notation]
> - $\tau^\star$ — the prediction risk of the source's constructed Gaussian student model, defined in its equation (4.3).
> - $\psi_1^\star$ — a positive threshold on the ratio $n/d$ above which the bound holds.
> - $\varepsilon$ — a small positive exponent in the range required for the ridge penalty.
> - $C$ — a constant in the bound.

## Remarks

- The source writes the width as `N`; this note writes $m$. The source's `\mathcal{R}_1(\lambda)` is the population risk of the estimator after one step.
- The bound is the starting point for [[One large first-layer gradient step learns nonlinear components for erf and tanh teachers]]: when the squared $L^2$ norm of the part of the teacher orthogonal to constants and linear functions is at least $10\tau^\star$, the trained kernel can beat the best kernel lower bound.
- The source says $\tau^\star$ is a Gaussian integral that can be computed numerically or analytically, and that it does not depend on the specific step size of order $\sqrt{m}$ (because a subset of output weights receives a good effective step).
