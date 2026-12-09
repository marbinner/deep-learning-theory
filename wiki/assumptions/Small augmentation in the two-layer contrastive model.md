---
type: assumption
aliases: [Small augmentation]
summary: The augmentation adds less variance than the data along every direction, so the update matrix of the contrastive gradient flow is positive definite.
axis: data
source: "[[jing2022dimensional]]"
locator: "Section 5.1 and Lemma 2"
review: draft
---

The augmentation of the [[Two-layer linear contrastive embedding model|two-layer linear contrastive model]] is small when the augmentation covariance $\hat{\Sigma}_1$ is smaller than the data covariance $\hat{\Sigma}_0$ along every direction, $\hat{\Sigma}_1 \prec \hat{\Sigma}_0$ ("no strong augmentation", Section 5.1 of the source); by [[Lemma 2 of the linear contrastive model]] the update matrix $M$ of its gradient flow is then positive definite, which the source uses as the standing condition of Section 5.

```quote
when there is no strong augmentation ($\hat{\Sigma}_{1}\prec\hat{\Sigma}_{0}$) and thus $X$ matrix remains PSD [...] with small augmentation, $X=\hat{\Sigma}_{0}-\hat{\Sigma}_{1}\succ 0$ is a positive-definite matrix.
```

> [!notation]
> - $M$ — the update matrix of the gradient flow of the linear contrastive model: $\frac{\mathrm{d}}{\mathrm{d}t} W = W M$.

## Remarks

- With small augmentation a single linear model does not dimensionally collapse (Section 5.1 of the source); the collapse that the [[Two-layer linear contrastive embedding model]] shows comes from the interaction of the two layers, not from the augmentation.
- The source writes the condition as `X = \hat{\Sigma}_{0} - \hat{\Sigma}_{1} \succ 0` (Section 5.2); this wiki writes $M$ for the source's `X`.