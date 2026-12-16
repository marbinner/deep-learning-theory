---
type: definition
kind: quantity
summary: The average fraction of augmented views whose assigned label disagrees with the label of the original input.
source: "[[saunshi2022understanding]]"
locator: "Definition 4.4"
review: draft
---

Let $y$ be the ground-truth label of an original input $x$ and let $g$ be a labeling function on augmented views. The **augmentation inconsistency** of $g$ with respect to the labels on original inputs is the average probability that the label $g(x')$ assigned to an augmented view $x'$ disagrees with the label $y$ of the input it was augmented from:

$$\Delta_{\mathcal{A}}(g,y)=\mathbb{E}_{x}\left[\mathbb{E}_{x'\sim\mathcal{A}(\cdot\mid x)}\left[\mathbf{1}\{g(x')\neq y\}\right]\right].$$

In the source the labels lie in $\{\pm 1\}$; for a labeling $g$ that is correct on every augmentation the inconsistency is zero, and a positive inconsistency is the fraction of augmented views on which the labels assigned to augmentations contradict the labels of the original inputs.

```quote
We define inconsistency of a labeling function $g\in\{\pm 1\}^{{{\mathcal{X}}}}$ on augmentations w.r.t. ground truth labeling ${\bar{y}^{\star}}\in\{\pm 1\}^{\bar{{\mathcal{X}}}}$ on original inputs as

$\displaystyle\Delta_{{\mathcal{A}}}(g,{\bar{y}^{\star}})=\mathop{\mathbb{E}}\limits_{\bar{x}}\left[\mathop{\mathbb{E}}\limits_{x\sim{\mathcal{A}}(\cdot\mid\bar{x})}\left[\mathbbm{1}\{g(x)\neq{\bar{y}^{\star}}(\bar{x})\}\right]\right]$
```

> [!notation]
> - $\mathcal{A}$ — the distribution of augmented views of an input; $\mathcal{A}(\cdot\mid x)$ is the distribution for input $x$.
> - $g$ — a labeling function on augmented views.
> - $\Delta_{\mathcal{A}}(g,y)$ — the augmentation inconsistency of $g$ relative to the labels $y$ on original inputs.

## Remarks

- The inconsistency is a property of a labeling of *augmentations*, not of the representation alone: the source minimizes the combination of the inconsistency and the feature regression loss over all binary labelings $g$, trading inconsistency against whether the fixed features can express $g$ (Theorem 4.5 and its discussion in Section B.4 of [[saunshi2022understanding]]).
- It is closely related to [[Labels are recoverable from augmentations]]: the minimum inconsistency over all labelings is at most the label-recovery error of the best classifier that predicts the original label from an augmentation, as the source notes after Theorem 4.5.
- In the source's transfer bound (Theorem 4.5 of [[saunshi2022understanding]]), the inconsistency appears linearly in the numerator, so the bound on downstream error grows with the fraction of augmentations whose class is not preserved.
