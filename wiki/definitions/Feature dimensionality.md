---
type: definition
kind: quantity
summary: The share of an embedding dimension that one feature occupies, measured by its squared length relative to the squared projections of every feature column on its own direction.
source: "[[elhage2022superposition]]"
locator: "Feature Dimensionality"
review: draft
---

For a [[Superposition (definition)|linear representation]] with embedding matrix $E \in \mathbb{R}^{m \times N}$, the **dimensionality** of feature $i$ is

$$D_i = \frac{\lVert E_{\cdot,i} \rVert^2}{\sum_{j=1}^{N} (\hat E_i \cdot E_{\cdot,j})^2},$$

where $\hat E_i = E_{\cdot,i} / \lVert E_{\cdot,i} \rVert$ is the unit vector in the direction of feature $i$.

```quote
Intuitively, the numerator represents the extent to which a given feature is represented, while the denominator is "how many features share the dimension it is embedded in" by projecting each feature onto its dimension. In the antipodal case, each feature participating in an antipodal pair will have a dimensionality of $D = 1/(1+1) = 1/2$ while features which are not learned will have a dimensionality of $0$. Empirically, it seems that the dimensionality of all features add up to the number of embedding dimensions when the features are "packed efficiently" in some sense.
```

> [!notation]
> - $D_i$ — the dimensionality of feature $i$: the fraction of a dimension it occupies.
> - $\hat E_i$ — the unit vector in the direction of feature $i$.

## Remarks

The numerator measures how strongly feature $i$ is represented; the denominator measures how many features share the dimension it is embedded in, by projecting each feature column onto the direction of feature $i$. The source writes `W` for the embedding matrix and $\hat{W_i}$ for the unit version of the column of feature $i$; this page writes $E$ and $\hat E_i$. A feature that is not learned has dimensionality zero, a feature with a dimension of its own has dimensionality one, and two equal-length features stored in an antipodal pair each have dimensionality $1/2$.
