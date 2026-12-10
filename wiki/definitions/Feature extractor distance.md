---
type: definition
kind: quantity
summary: The distance between two feature extractors with orthonormal rows, the smallest spectral norm of their difference after a rotation.
source: "[[kumar2022fine]]"
locator: "Definition 3.1"
review: draft
---

The **feature extractor distance** between two feature extractors $\Phi, \Phi' \in \mathbb{R}^{\kappa \times d}$ with orthonormal rows is

$$\operatorname{dist}(\Phi,\Phi')=\min_{U}\lVert \Phi-U\Phi'\rVert_2,$$

where the minimum is over rotation matrices $U \in \mathbb{R}^{\kappa \times \kappa}$ and the norm is the spectral norm.

```quote
The distance between feature extractors $B,B^{\prime}\in\mathbb{R}^{k\times d}$ (with orthonormal rows) is given by (where the min is over rotation matrices $U\in\mathbb{R}^{k\times k}$):
```

> [!notation]
> - $\operatorname{dist}$ — the distance between two feature extractors.
> - $\Phi$ — the feature extractor.
> - $\kappa$ — the number of pretrained features.
> - $U$ — a rotation matrix.

## Remarks

- The source writes the distance as `d(B,B')`. This note writes $\operatorname{dist}$ because the wiki uses $d$ for the input dimension.
- The rows of a feature extractor are defined only up to a rotation, which is why the minimum is taken: two extractors that differ by a rotation compute the same features with a rotated head.