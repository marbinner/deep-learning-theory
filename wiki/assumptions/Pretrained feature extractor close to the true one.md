---
type: assumption
summary: The pretrained feature extractor is within a small distance of the true one, both having orthonormal rows.
axis: initialization
source: "[[kumar2022fine]]"
locator: "Section 3.1"
review: draft
---

There are true parameters $\Phi^\star$ and $v^\star$, with the rows of $\Phi^\star$ orthonormal. The pretrained extractor $\Phi_0$ also has orthonormal rows and is close to the true one:

$$\operatorname{dist}(\Phi_0,\Phi^\star)\le\Delta .$$

```quote
For simplicity, we assume the models are well-specified i.e. $y=v_{\star}^{\top}B_{\star}x$ where $v_{\star}\in\mathbb{R}^{k}$ and $B_{\star}\in\mathbb{R}^{k\times d}$. [...] As in prior work (Tripuraneni et al., 2020) suppose $B_{\star},B_{0}$ have been orthogonalized to have orthonormal rows. Suppose we have a pretrained feature extractor $B_{0}$ close to $B_{\star}$, so $d(B_{0},B_{\star})\leq\epsilon$ where the distance $d$ is defined below:
```

> [!notation]
> - $\Delta$ — an upper bound on the distance from the pretrained extractor to the true one.
> - $\operatorname{dist}$ — the distance between two feature extractors.
> - $\Phi_0$ — the pretrained feature extractor.
> - $\Phi^\star$ — the true feature extractor.
> - $v^\star$ — the true head.

## Remarks

- The source writes the distance as `d(B_0,B_*)` and its bound as `\epsilon`. This note writes $\operatorname{dist}$ because $d$ is the input dimension, and $\Delta$ because the letter `epsilon` is the additive error of [[Task diversity]] on this page.
- The condition says that pretraining has found the features that the downstream task uses, up to a rotation and a small error. The source calls this having "good" pretrained features, and notes that the task diversity condition of [[tripuraneni2020theory|Tripuraneni et al. 2020]] is sufficient for it.