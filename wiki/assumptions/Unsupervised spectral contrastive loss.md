---
type: assumption
summary: "The objective is the unsupervised spectral contrastive loss: negative inner products of augmentations of the same example plus squared inner products of all augmentation pairs."
axis: objective
source: "[[xue2023which]]"
locator: "Section 3.4, Eq. (1)"
review: draft
---

Training minimizes the unsupervised spectral contrastive loss

$$\mathcal{L}_{\mathrm{UCL}}(\theta)=-2\hat{\mathbb{E}}_{i\in[n],x\in\mathcal{A}_i,x^+\in\mathcal{A}_i}\bigl[f(x;\theta)^\top f(x^+;\theta)\bigr]+\hat{\mathbb{E}}_{x\in\hat{\mathcal{D}}_{\mathrm{aug}},x^-\in\hat{\mathcal{D}}_{\mathrm{aug}}}\bigl[(f(x;\theta)^\top f(x^-;\theta))^2\bigr],$$

where $\mathcal{A}_i$ is the set of augmentations of example $i$ and $\hat{\mathbb{E}}$ is the empirical expectation.

```quote
For unsupervised contrastive learning, we use the unsupervised spectral contrastive loss popular in prior theoretical and empirical work (HaoChen et al., 2021; Saunshi et al., 2022; HaoChen & Ma, 2022)
[...]
Let $\mathcal{A}_{i}$ denote the set of augmentations in $\hat{\mathcal{D}}_{\text{aug}}$ generated from the $i$-th original example with $\mathscr{A}(\cdot)$.
```

> [!notation]
> - $\mathcal{L}_{\mathrm{UCL}}$ — the unsupervised spectral contrastive loss.
> - $\mathcal{A}_i$ — the augmentations of example $i$.
> - $\hat{\mathbb{E}}$ — the empirical expectation.
> - $\hat{\mathcal{D}}_{\mathrm{aug}}$ — the augmented dataset.

## Remarks

The source also defines the supervised spectral contrastive loss and a joint weighted sum of the two losses, and proves results for those as well; the result note is about the unsupervised loss.
