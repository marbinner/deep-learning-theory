---
type: result
kind: theorem
summary: "For a minimizer of the population spectral contrastive loss in sufficiently high dimension, linear-probe error is at most Õ(α/ρ²), where α is the label-recovery error from augmentations."
rigor: proved
provenance: published
source: "[[haochen2021provable]]"
locator: "Theorem 3.8"
assumes: ["[[Labels are recoverable from augmentations]]", "[[Expressivity of the hypothesis class for spectral contrastive loss]]", "[[Population spectral contrastive loss]]"]
independent-of: [initialization, algorithm]
about: ["[[Contrastive learning theory]]"]
review: draft
---

Let $r$ be the representation dimension and $c$ the number of underlying classes. Suppose [[Labels are recoverable from augmentations]] holds with error $\alpha$, the hypothesis class satisfies [[Expressivity of the hypothesis class for spectral contrastive loss]], and $r\geq 2c$. Let $h^\star_{\mathrm{pop}}$ be a minimizer of the [[Population spectral contrastive loss]] that lies in the hypothesis class. Then the linear-probe error $\mathcal{E}(h^\star_{\mathrm{pop}})$ on the original inputs satisfies

$$\mathcal{E}(h^\star_{\mathrm{pop}})\leq\widetilde{O}\left(\frac{\alpha}{\rho^2_{\lfloor r/2\rfloor}}\right),$$

where $\rho_i$ is the sparsest $i$-partition conductance of the population augmentation graph (Definition 3.4 of the source) and $\widetilde{O}$ hides constants and logarithmic factors in $r$. In particular, $\alpha=0$ when augmentations of different classes are disconnected, and the bound then guarantees exact recovery.

```quote
Assume the representation dimension $k\geq 2r$ and Assumption 3.6 holds for $\alpha>0$. Let $\mathcal{F}$ be a hypothesis class that satisfies Assumption 3.7 and let ${f^{*}_{\textup{pop}}}\in\mathcal{F}$ be a minimizer of $\mathcal{L}({f})$.
Then, we have

$\displaystyle\mathcal{E}({f^{*}_{\textup{pop}}})\leq\widetilde{O}\left(\alpha/\rho^{2}_{\lfloor k/2\rfloor}\right).$
```

> [!notation]
> - $r$ — the representation dimension; the source writes $k$.
> - $c$ — the number of underlying classes; the source writes $r$.
> - $\alpha$ — the label-recovery error of [[Labels are recoverable from augmentations]].
> - $h^\star_{\mathrm{pop}}$ — a population minimizer of the spectral contrastive loss in the hypothesis class.
> - $\mathcal{E}$ — the linear-probe classification error of a representation on the original inputs.
> - $\rho_i$ — the sparsest $i$-partition Dirichlet conductance of the population augmentation graph: the smallest conductance of any partition into $i$ non-empty sets; $\rho_i$ increases with $i$.
> - $\widetilde{O}$ — an upper bound up to constants and logarithmic factors in the representation dimension.

## Proof

The source proves the theorem in Appendix B.2 of [[haochen2021provable]] by decomposing the representation into the top eigenvectors of the normalized adjacency matrix of the augmentation graph (Lemma 3.2), using [[Labels are recoverable from augmentations]] to control the boundary between class regions (Lemma B.5) and bounding the linear-probe approximation error by the spectral gap. Appendix B.1 proves a generalization in which $r/2$ is replaced by any constant fraction of $r$.

## Remarks

- The bound is an upper bound on linear-probe error for the population minimizer of the spectral contrastive loss; it is not a lower bound saying a label is impossible to predict, and it does not by itself describe a trained network or a particular optimiser.
- The error grows linearly with $\alpha$, the error with which labels can be recovered from augmented views; an augmentation that changes the class increases $\alpha$ and with it the guaranteed error, at fixed spectral gap. The relation between $\alpha$ and the inconsistency of a labeling on augmentations is given in [[Augmentation inconsistency]].
- The source assumes a hypothesis class that contains a global minimizer ([[Expressivity of the hypothesis class for spectral contrastive loss]]); its finite-sample extension and the relaxation to approximate realizability are in Sections 4.1–4.2 of the source.
- When the augmentation distributions are disjoint, the spectral gap $\rho$ can fail to separate classes and the guarantee can become vacuous; [[saunshi2022understanding]] proves this for approximately disjoint augmentations (Lemma 4.4 of that paper).
