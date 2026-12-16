---
type: definition
kind: object
axis: objective
summary: A contrastive objective on augmented views equal to minus twice the inner product of positive pairs plus the squared inner product of independently drawn augmentations.
source: "[[haochen2021provable]]"
locator: "Section 3.2"
review: draft
---

For a representation $f$ from the set of augmented inputs to $\mathbb{R}^r$, let $x,x'$ be a pair of augmented views of the same natural input and let $x''$ be an augmented input drawn independently of $x$. The **population spectral contrastive loss** is

$$\mathcal{S}(f)=-2\mathbb{E}_{x,x'}\left[f(x)^{\top}f(x')\right]+\mathbb{E}_{x,x''}\left[\left(f(x)^{\top}f(x'')\right)^2\right].$$

The expectation is over the augmentation distribution of the population data; the source calls the empirical average over a finite pretraining set the empirical spectral contrastive loss (Section 4.1).

```quote
Somewhat surprisingly, we prove that this feature extractor can be also recovered (up to some linear transformation) by minimizing the following population objective which is a variant of the standard contrastive loss:

$\displaystyle\mathcal{L}({f})=-2\cdot\mathrm{\mathbb{E}}_{x,x^{+}}\left[f(x)^{\top}f(x^{+})\right]+\mathrm{\mathbb{E}}_{x,x^{-}}\big[\left(f(x)^{\top}f(x^{-})\right)^{2}\big],$

where $(x,x^{+})$ is a pair of augmentations of the same datapoint, $(x,x^{-})$ is a pair of independently random augmented data, and $f$ is a parameterized function from augmented data to $\mathbb{R}^{k}$. Figure 1 (right) illustrates the relationship between the eigenvector matrix and the learned representations.
We call this loss the population spectral contrastive loss.
```

> [!notation]
> - $\mathcal{S}$ — the population spectral contrastive loss; the source writes `L({f})`.
> - $r$ — the output dimension of the representation; the source writes `k`.

## Remarks

- The source shows that minimizers of $\mathcal{S}$ recover the top eigenvectors of the normalized adjacency matrix of the population augmentation graph, up to row scaling and a linear transformation (Lemma 3.2 and Section 3.2 of [[haochen2021provable]]).
- The same loss, with a finite augmentation set and expectations written explicitly, is the spectral contrastive loss used by [[saunshi2022understanding]] (Equation 2 of that paper).
