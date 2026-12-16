---
type: result
summary: If training has compositional and sufficient support and two functions with the same composition have component representations agreeing at one training point, agreement on training extends to every tested combination.
rigor: proved
kind: theorem
provenance: published
source: "[[wiedemer2023compositional]]"
locator: "Theorem 1"
assumes: ["[[Compositional support of the training distribution]]", "[[Sufficient support of the training distribution]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
shows: ["[[Compositional generalization (definition)]]"]
uses: []
models: []
architectures: []
about: ["[[Compositional generalization]]"]
review: draft
---

Let the training distribution $P$ have compositional support with respect to the test distribution $Q$ and sufficient support with respect to the true target function with composition function $C$. Suppose the true function and the model share $C$ and the component latent spaces, their composition function and component functions satisfy the regularity conditions of the theorem (differentiable, Lipschitz in the component representations, continuous in the latents), and their component representations agree at an initial point of the training support, as in assumption (A4) of the theorem. Then, if the model agrees with the true function on the training distribution $P$, it agrees with it on the whole test distribution $Q$, including component combinations never seen together in training. The source does not restrict the model to a particular architecture or training algorithm; the proof reconstructs the Jacobian of each component function from the Jacobian of the composition using sufficient support.

```quote
Let $P$, $Q$ be arbitrary distributions over latents $\boldsymbol{z}=(\boldsymbol{z}_{1},...,\boldsymbol{z}_{K})\in\mathcal{Z}$. Let $\boldsymbol{f},\boldsymbol{\hat{f}}$ be functions with compositional representations in the sense of definition 1 that share $\{\boldsymbol{C},\mathcal{Z}_{1},...,\mathcal{Z}_{K}\}$, but use arbitrary $\{\boldsymbol{\varphi}_{1},...,\boldsymbol{\varphi}_{K},\mathcal{\tilde{X}}_{1},...,\mathcal{\tilde{X}}_{K}\},\{\boldsymbol{\hat{\varphi}}_{1},...,\boldsymbol{\hat{\varphi}}_{K},\mathcal{\hat{X}}_{1},...,\mathcal{\hat{X}}_{K}\}$. [...] There exists an initial point $\boldsymbol{p}^{0}\in\supp P$ such that $\boldsymbol{\varphi}(\boldsymbol{p}^{0})=\boldsymbol{\hat{\varphi}}(\boldsymbol{p}^{0})$. Then $\boldsymbol{\hat{f}}$ generalizes to $Q$, i.e. $\boldsymbol{f}\underset{P}{\equiv}\boldsymbol{\hat{f}}\implies\boldsymbol{f}\underset{Q}{\equiv}\boldsymbol{\hat{f}}$.
```

## Proof

Proved in Appendix A of [[wiedemer2023compositional]] by reconstructing the Jacobian of each component function from the observable Jacobian of the composition and integrating from the initial point of assumption (A4).

## Remarks

- The result is stated in the infinite-data limit and assumes the composition function is known and shared; it is a statement about functions that agree on the training distribution, not about whether training finds such a function.
- Experiments in the source show that gaps in support (violating compositional support) cause failure where the gap lies, and insufficient variability along the support (violating sufficient support) causes a large drop; an alpha-compositing model violates sufficient support yet generalizes, so the conditions are sufficient and not necessary (Section 4, Table 1).
