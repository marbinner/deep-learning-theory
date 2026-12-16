---
type: conjecture
summary: After small first-layer gradient steps, the singular values of the trained feature matrix and the squared overlap of its top left singular vector with new labels agree with those of the Gaussian equivalent model.
status: open
provenance: published
source: "[[ba2022highdimensional]]"
locator: "Conjecture 4"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Proportional growth of samples, input dimension and width]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Lipschitz teacher with sub-Gaussian label noise]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Smooth centered activation with nonzero linear Hermite coefficient]]", "[[Odd activation with bounded derivatives]]", "[[One first-layer gradient step with learning rate of order one]]"]
uses: ["[[Gaussian surrogate model]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

Under the proportional limit with isotropic Gaussian inputs, Gaussian initialization, a smooth centered odd activation, and one first-layer gradient step with learning rate $\eta = \Theta(1)$, take new training data and labels independent of the trained first-layer weights. Form the trained feature matrix and the Gaussian equivalent feature matrix with independent Gaussian noise and the matching mean and linear part. Then, with probability tending to one, all singular values of the trained and Gaussian equivalent feature matrices agree up to $o(1)$, and the squared overlap of the top left singular vector of each matrix with the normalized new label vector agrees up to $o(1)$. The source says this would predict both the isolated eigenvalue of the conjugate kernel and the label alignment of its spike, and illustrates the prediction numerically.

```quote
Assume $\sigma$ is an odd function44
4

The odd activation $\sigma$ ensures that the initialized $\mathbf{CK}_{0}$ does not contain “uniformative” spikes – see [BP22]. in addition to Assumption 1, and $\eta=\Theta(1)$.
Given new training data/labels $\tilde{\boldsymbol{X}},\tilde{\boldsymbol{y}}$ (independent of $\boldsymbol{W}_{1}$), define $\boldsymbol{\Phi}=\frac{1}{\sqrt{N}}\sigma(\tilde{\boldsymbol{X}}\boldsymbol{W}_{1}),\bar{\boldsymbol{\Phi}}=\frac{1}{\sqrt{N}}\mathopen{}\mathclose{{\left(\mu_{1}\tilde{\boldsymbol{X}}\boldsymbol{W}_{1}+\mu_{2}\boldsymbol{Z}}}\right),$
where $[\boldsymbol{Z}]_{i,j}\stackrel{{\scriptstyle\mathrm{\tiny{i.i.d.}}}}{{\sim}}\mathcal{N}(0,1)$, and denote the left leading singular vectors of $\boldsymbol{\Phi},\bar{\boldsymbol{\Phi}}$ as $\boldsymbol{u}_{1},\bar{\boldsymbol{u}}_{1}$, respectively. We conjecture

$$\mathopen{}\mathclose{{\left|s_{i}(\boldsymbol{\Phi})-s_{i}(\bar{\boldsymbol{\Phi}})}}\right|=o_{d,\mathbb{P}}(1),~\forall i\in[n];\quad|\langle\boldsymbol{u}_{1},\tilde{\boldsymbol{y}}/\mathopen{}\mathclose{{\left\|{\tilde{\boldsymbol{y}}}}}\right\|\rangle|^{2}=|\langle\bar{\boldsymbol{u}}_{1},\tilde{\boldsymbol{y}}/\mathopen{}\mathclose{{\left\|{\tilde{\boldsymbol{y}}}}}\right\|\rangle|^{2}+o_{d,\mathbb{P}}(1).$$
```

## Remarks

- The conjecture is about a fixed number of small steps; it complements [[Gaussian equivalence of the test risk after a fixed number of first-layer gradient steps]], which is about the prediction risk of ridge regression rather than the singular values themselves.
- The source writes the width as `N`; this note writes $m$.
- The source says the conjecture matches Figure 4, where the bulk spectrum is unchanged and an isolated spike appears whose location and label overlap are predicted by the Gaussian equivalent model.
