---
type: result
summary: For any embedding matrix, the capacities of all features sum to at most the number of embedding dimensions.
rigor: proved
kind: theorem
provenance: published
source: "[[scherlis2022polysemanticity]]"
locator: "Appendix F"
uses: ["[[Feature capacity]]"]
about: ["[[Superposition]]"]
review: draft
---

For any embedding matrix $E \in \mathbb{R}^{m \times N}$ and the [[Feature capacity|capacities]] $C_i$ it defines,

$$\sum_{i=1}^{N} C_i \le m.$$

An embedding that attains equality is called *efficient* in the source.

## Proof

In the source, Appendix F. The capacities are the squared diagonal entries of an inner-product matrix whose rows are unit vectors. Cauchy–Schwarz bounds each entry by the squared norm of a column of an orthonormal basis matrix for the row space, and summing the bounds over the features gives the rank of that inner-product matrix (`U` in the source), which is at most $m$.

## Remarks

The bound is what makes capacity a scarce resource: a representation with more features than dimensions cannot give every feature a capacity of one.
