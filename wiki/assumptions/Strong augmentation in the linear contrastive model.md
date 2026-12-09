---
type: assumption
aliases: [Strong augmentation]
summary: The augmentation adds enough variance that the covariance of the augmented views exceeds the covariance of the data along some direction.
axis: data
source: "[[jing2022dimensional]]"
locator: "Section 4.1, Lemma 2 and Theorem 1"
review: draft
---

The augmentation of the [[Linear contrastive embedding model|linear contrastive model]] is strong when the update matrix $M$ of its gradient flow has a negative eigenvalue. By [[Lemma 2 of the linear contrastive model]], $M$ is the difference of a weighted data covariance $\hat{\Sigma}_0$ and a weighted augmentation covariance $\hat{\Sigma}_1$, so this is the case when the augmentation covariance exceeds the data covariance along some direction: $\hat{\Sigma}_1 \not\prec \hat{\Sigma}_0$.

```quote
With fixed matrix $X$ (defined in Eqn 6) and strong augmentation such that $X$ has negative eigenvalues, the weight matrix $W$ has vanishing singular values.
```

> [!notation]
> - $M$ — the update matrix of the gradient flow of the linear contrastive model: $\frac{\mathrm{d}}{\mathrm{d}t} W = W M$.
> - $\hat{\Sigma}_0$ — the weighted data covariance: the sum over pairs of examples of the weights times the outer product of their difference.
> - $\hat{\Sigma}_1$ — the weighted augmentation covariance: the sum over examples of the weights times the outer product of the difference of an example and its augmented view.

## Remarks

- The source states the theorem for the case where $M$ has negative eigenvalues and calls it "strong augmentation"; the inequality $\hat{\Sigma}_1 \prec \hat{\Sigma}_0$ on the other hand is what the source calls no strong augmentation (Section 5.1).
- The source writes the update matrix as `X` and defines it in its Equation 6; this wiki writes $M$, because $X$ is the matrix of the training inputs throughout the wiki.
- In the toy experiment of the source, the augmentation is additive Gaussian noise whose covariance has an $8 \times 8$ zero block and an $8 \times 8$ block equal to $k$ times the identity, and $k$ is the augmentation amplitude: larger $k$ is stronger augmentation (Section 4.2).
- For a nonlinear network the source says the collapsing condition still depends on strong augmentation but is interpreted through higher-order statistics of the augmentation and the manifold it acts on, conditioned on the capacity of the network (Section 4.2).