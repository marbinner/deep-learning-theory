---
type: result
summary: With erf or tanh activation matching the teacher, one large first-layer gradient step gives a test risk of order d over n or below the squared nonlinear part of the teacher.
rigor: proved
kind: corollary
provenance: published
source: "[[ba2022highdimensional]]"
locator: "Corollary 12"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Proportional growth of samples, input dimension and width]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Single-index teacher with sub-Gaussian label noise]]", "[[Smooth centered activation with nonzero linear Hermite coefficient]]", "[[First-layer gradient steps then ridge regression on an independent sample]]", "[[Bounded activation]]"]
excludes: ["[[Gaussian equivalence (definition)]]"]
quantity: ["[[Population risk]]"]
uses: ["[[One large first-layer gradient step bounds the test risk by the constructed student risk plus kernel terms]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

Under the assumptions of [[One large first-layer gradient step bounds the test risk by the constructed student risk plus kernel terms]], there is a threshold on the sample-to-dimension ratio above which, with probability tending to one in the proportional limit, the population risk of ridge regression on the features after one first-layer gradient step of size $\Theta(\sqrt{m})$ has the following behavior. When the activation and the teacher link are both the error function, the risk is $O(d/n)$ and vanishes when $n/d$ is large. When both are the hyperbolic tangent, the risk is strictly smaller than the squared $L^2$ norm of the part of the teacher orthogonal to constants and linear functions. In both cases ridge regression on the trained features beats the kernel lower bound, so the large-step trained features cannot be described by the Gaussian equivalence property that requires the risk to stay above that nonlinear term.

```quote
Under the same conditions as Theorem 11, there exists some constant $\psi_{1}^{*}$ such that for any $\psi_{1}>\psi_{1}^{*}$, the following holds with probability 1 when $n,d,N\to\infty$ proportionally:

- •

For $\sigma=\sigma^{*}=\mathrm{erf}$, $\mathcal{R}_{1}(\lambda)=\mathcal{O}\mathopen{}\mathclose{{\left(\nicefrac{{d}}{{n}}}}\right)$, which vanishes if $\psi_{1}$ is large.

- •

For $\sigma=\sigma^{*}=\mathrm{tanh}$, we have $\mathcal{R}_{1}(\lambda)<\mathopen{}\mathclose{{\left\|{\mathsf{P}_{>1}f^{*}}}}\right\|_{L^{2}}^{2}$.
```

## Remarks

- The source says the separation occurs only for specific pairs of activation and teacher link for which $\tau^\star$ is small and adds that in general learning a good representation likely needs more than one gradient step.
- The source writes the width as `N`; this note writes $m$. The threshold $\psi_1^\star$ is the threshold on $n/d$ of Corollary 12.
