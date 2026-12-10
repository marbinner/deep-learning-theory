---
type: definition
kind: object
summary: The loss of Barlow Twins is the squared distance of the cross-correlation matrix of the two branches' embeddings from the identity, so its minimum makes the features uncorrelated across the two views.
axis: objective
source: "[[balestriero2022]]"
locator: "Equation (5)"
review: draft
---

Let the two branches of a Siamese network produce the matrices $Z_{\mathrm{left}} \in \mathbb{R}^{n \times m}$ and $Z_{\mathrm{right}} \in \mathbb{R}^{n \times m}$ of embeddings, row $i$ being the embedding of the $i$-th example under each view, and let $C \in \mathbb{R}^{m \times m}$ be their cross-correlation matrix,

$$C_{jk} = \frac{\langle (Z_{\mathrm{left}})_{:,j}, (Z_{\mathrm{right}})_{:,k} \rangle}{\lVert (Z_{\mathrm{left}})_{:,j} \rVert \, \lVert (Z_{\mathrm{right}})_{:,k} \rVert + \varepsilon} .$$

The **Barlow Twins loss** is

$$\mathcal{L}_{\mathrm{BT}} = \sum_{k=1}^{m} (C_{kk} - 1)^2 + \beta \sum_{k=1}^{m}\sum_{k' \ne k} C_{k'k}^2 , \qquad \beta > 0 .$$

The first sum asks each feature to correlate with itself perfectly across the two views; the second asks different features to be uncorrelated.

```quote
BarlowTwins (Zbontar et al., 2021) proposes yet a slightly different approach based on observing two views of a dataset ${\bm{X}}^{\prime}$ denoted as ${\bm{X}}_{\rm left}$ and ${\bm{X}}_{\rm right}$ and with corresponding embeddings ${\bm{Z}}_{\rm left}$ and ${\bm{Z}}_{\rm right}$. The same row of those left/right matrices are the positive pairs. Denoting by ${\bm{C}}$ the $K\times K$ cross-correlation matrix between ${\bm{Z}}_{\rm left}$ and ${\bm{Z}}_{\rm right}$, we obtain the loss

$$\mathcal{L}_{\rm BT}=\sum_{k=1}^{K}(({\bm{C}})_{k,k}-1)^{2}+\alpha\sum_{k^{\prime}\not=k}({\bm{C}})_{k,k}^{2},\;\alpha>0.$$

Notice that $({\bm{C}})_{i,j}$ falls back to measuring the cosine similarity between the $i^{\rm th}$ column of ${\bm{Z}}_{\rm left}$ and the $j^{\rm th}$ column of ${\bm{Z}}_{\rm right}$
```

> [!notation]
> - $Z_{\mathrm{left}}$, $Z_{\mathrm{right}}$ — the matrices of embeddings of the two branches, in $\mathbb{R}^{n \times m}$: row $i$ is the embedding of example $i$.
> - $C$ — the cross-correlation matrix of the two branches, in $\mathbb{R}^{m \times m}$.
> - $\beta$ — the weight of the off-diagonal terms of the Barlow Twins loss.
> - $\varepsilon$ — a small constant that keeps the denominator away from zero.

## Remarks

- The source writes the cross-correlation matrix as `{\bm{C}}`, the representation dimension as `K` and the weight of the off-diagonal terms as `\alpha`; this wiki writes $C$, $m$ and $\beta$.
- The source's second sum is printed with the index $k$ in `({\bm{C}})_{k,k}`; the definition above writes $C_{k'k}$, the off-diagonal entries that the text describes, and the quote keeps the printed form.
- The loss does not mention the relation matrix of the dataset: it is a function of the two branches' embeddings alone, and the relation enters only through which rows are the positive pairs.
- The source introduces the loss as the one of Barlow Twins and cites the paper that proposed it; this note follows the source's formulation.
