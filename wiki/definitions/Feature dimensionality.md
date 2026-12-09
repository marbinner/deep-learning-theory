---
type: definition
kind: quantity
summary: The share of an embedding dimension that one feature occupies, measured by its squared length relative to its overlaps with all feature directions.
source: "[[elhage2022superposition]]"
locator: "Feature Dimensionality"
review: draft
---

For a [[Superposition (definition)|linear representation]] with embedding matrix $E \in \mathbb{R}^{m \times N}$, the **dimensionality** of feature $i$ is

$$D_i = \frac{\lVert E_{\cdot,i} \rVert^2}{\sum_{j=1}^{N} (E_{\cdot,i} \cdot \hat E_j)^2},$$

where $\hat E_j = E_{\cdot,j} / \lVert E_{\cdot,j} \rVert$ is the unit vector in the direction of feature $j$.

> [!notation]
> - $D_i$ — the dimensionality of feature $i$: the fraction of a dimension it occupies.
> - $\hat E_j$ — the unit vector in the direction of feature $j$.

## Remarks

The numerator measures how strongly feature $i$ is represented; the denominator measures how many feature directions share the direction it is embedded in. A feature that is not learned has dimensionality zero, a feature with a dimension of its own has dimensionality one, and two equal-length features stored in an antipodal pair each have dimensionality $1/2$.
