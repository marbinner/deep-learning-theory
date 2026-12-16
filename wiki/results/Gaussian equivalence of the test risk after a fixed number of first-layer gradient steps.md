---
type: result
summary: After any fixed number of first-layer gradient steps with a learning rate of order one, the test risk of ridge regression on the trained features equals that of the Gaussian surrogate.
rigor: proved
kind: theorem
provenance: published
source: "[[ba2022highdimensional]]"
locator: "Theorem 5"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Proportional growth of samples, input dimension and width]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Single-index teacher with sub-Gaussian label noise]]", "[[Smooth centered activation with nonzero linear Hermite coefficient]]", "[[Odd activation with bounded derivatives]]", "[[First-layer gradient steps then ridge regression on an independent sample]]"]
shows: ["[[Gaussian equivalence (definition)]]"]
quantity: ["[[Population risk]]"]
uses: ["[[Gaussian surrogate model]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

In the proportional regime, take isotropic Gaussian inputs, a [[Two-layer network]] with [[Gaussian initialization of both layers of a two-layer network|Gaussian initialization]] and a smooth centered activation that also has bounded derivatives and is odd, a single-index teacher with sub-Gaussian label noise, and the squared loss. The first layer takes a fixed number $t$ of full-batch gradient steps at learning rate $\eta = \Theta(1)$, and the output layer is then fitted by ridge regression on an independent sample. Then for every fixed integer $t$ and every ridge penalty $\lambda > 0$, the population risk of ridge regression on the trained conjugate-kernel features differs by $o_{\mathrm{P}}(1)$ from the population risk of the [[Gaussian surrogate model|Gaussian surrogate]] of those features. This is the [[Gaussian equivalence (definition)|Gaussian equivalence]] property for the trained feature map, and it requires only that $t$ stay fixed as the sizes grow.

```quote
Given Assumptions 1, 2, and in addition assume the activation $\sigma$ is an odd function.
If the learning of $\boldsymbol{W}_{\!t}$ in (2.1) and estimation of $\hat{\boldsymbol{a}}_{\lambda}$ in (4.1) are performed on independent training data $\boldsymbol{X}$ and $\tilde{\boldsymbol{X}}$, respectively, then for any fixed $t\in\mathbb{N}$, the GET holds after the first-layer weights are optimized for $t$ gradient steps with learning rate $\eta=\Theta(1)$; that is, for trained CK feature $\boldsymbol{\phi}_{\mathrm{CK}}(\boldsymbol{x})=\frac{1}{\sqrt{N}}\sigma(\boldsymbol{W}_{\!t}^{\top}\boldsymbol{x})$ and $\lambda>0$,

$\displaystyle\mathopen{}\mathclose{{\left|\mathcal{R}_{\mathrm{CK}}(\lambda)-\mathcal{R}_{\mathrm{GE}}(\lambda)}}\right|=o_{d,\mathbb{P}}(1).$

(4.2)
```

## Remarks

- The source says the equivalence can hold even though the trained weights are no longer independent, because the displacement $W_t - W_0$ remains small and the neurons remain nearly orthogonal (paragraph after Theorem 5).
- The theorem covers a fixed number of steps only: the source emphasizes that $t$ may not grow with $n$, and reports empirically that the equivalence can fail when the first layer is trained longer (Appendix A.1).
- The source writes the width as `N`; this note writes $m$. The source's `\mathcal{R}_{\mathrm{CK}}` and `\mathcal{R}_{\mathrm{GE}}` are the population risks of ridge regression on the trained and Gaussian-surrogate features.
