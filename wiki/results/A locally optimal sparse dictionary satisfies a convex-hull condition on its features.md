---
type: result
summary: At a local optimum of nonnegative L1 dictionary learning, the negative cosines between one atom and the others lie in the convex hull of the normalized codes observed while that atom is inactive.
rigor: proved
kind: proposition
provenance: published
source: "[[dorrell2026optimality]]"
locator: "Section 4, equation (6)"
assumes: ["[[Nonnegative sparse dictionary learning with an L1 penalty]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
review: draft
---

Consider [[Nonnegative sparse dictionary learning with an L1 penalty|nonnegative L1-penalized dictionary learning]] with unit-norm atoms and a finite dataset. At a locally optimal dictionary, for each atom $j$, the vector whose entries are the negative cosine similarities between atom $j$ and the other atoms must lie in the convex hull of a set of normalized code vectors observed on the datapoints where atom $j$ is inactive. The normalization divides each code coordinate by the absolute minimum of that coordinate across datapoints.

```quote
The left hand side is a $d_{z}$-dimensional vector of cosine similarities between ${\bm{w}}_{d}$ and each of the other dictionary elements. The equation states that this vector of cosines must lie within the convex hull of the normalised data observed when feature $d$ is off. This enforces a relationship between optimal features’ directions and joint-distributions.
```

## Proof

The source derives the condition in its Section 4 ("Necessary Feature Relations") from a first-order perturbation of the latent code within the span of the dictionary atoms, using the subgradients and dual feasibility conditions of the nonsmooth objective, in Appendix B; it is the dictionary-learning analogue of the condition of Gribonval and Schnass (2010) for a complete basis dictionary.

## Remarks

The condition is necessary, not sufficient for a local optimum, and the source says its conditions are derived for vanilla dictionary learning rather than a particular encoder. The source writes the atom as `{\bm{w}}_{d}` and the normalized code vector as `\bar{\bm{z}}^{[i]}/|\min_{j}\bar{\bm{z}}^{[j]}|`, and calls the vector a vector of cosine similarities with the sign convention of equation (6); this page uses $v_j$ for the atom. The source tests the pairwise form on a vanilla sparse autoencoder trained on layer 8 of GPT-2 small on OpenWebText, finding no pairwise violations among 3,700 sufficiently active features in distribution and increasing violations when the autoencoder is applied to other layers or datasets.
