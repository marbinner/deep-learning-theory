---
type: result
summary: Under the small-step Gaussian equivalence assumptions, the population risk of the Gaussian surrogate is at least the squared norm of the teacher's component above degree one.
rigor: proved
kind: proposition
provenance: published
source: "[[ba2022highdimensional]]"
locator: "Fact 6"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Proportional growth of samples, input dimension and width]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Single-index teacher with sub-Gaussian label noise]]", "[[Smooth centered activation with nonzero linear Hermite coefficient]]", "[[Odd activation with bounded derivatives]]", "[[First-layer gradient steps then ridge regression on an independent sample]]"]
quantity: ["[[Population risk]]"]
uses: ["[[Gaussian surrogate model]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

Under the same assumptions as [[Gaussian equivalence of the test risk after a fixed number of first-layer gradient steps]], for any positive ratios of samples and width to dimension and any ridge penalty $\lambda > 0$, the population risk of the Gaussian surrogate is at least the squared $L^2$ norm of the part of the teacher orthogonal to constants and linear functions. Thus the Gaussian equivalent description of the small-step trained features cannot learn the nonlinear component of a single-index target.

```quote
On the other hand, the GET also implies that the kernel estimator is essentially “linear” in high dimensions. For the squared loss, it is straightforward to verify that the Gaussian equivalent model cannot learn the nonlinear component of the target function $\textsf{P}_{>1}f^{*}$ as follows.

#### Fact 6 .

Under the same assumptions as Theorem 5, $\mathcal{R}_{\mathrm{GE}}(\lambda)\geq\mathopen{}\mathclose{{\left\|{\textsf{P}_{>1}f^{*}}}}\right\|_{L^{2}}^{2}$ for any $\psi_{1},\psi_{2}$ and $\lambda>0$.
```

## Remarks

- The source writes the projection orthogonal to constants and linear functions as $\textsf{P}_{>1}$; this note writes it in words.
- Together with [[Gaussian equivalence of the test risk after a fixed number of first-layer gradient steps]], the bound says that at learning rate $\eta = \Theta(1)$ the trained kernel cannot outperform the best linear model on the input. The source concludes that learning a nonlinear target requires violating the Gaussian equivalence property; see [[One large first-layer gradient step learns nonlinear components for erf and tanh teachers]].
