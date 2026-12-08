---
type: result
summary: In the harmonic expansion of a two-layer ReLU network without a bias term, the coefficients at odd degrees above one vanish, so those frequencies cannot be represented.
rigor: proved
kind: theorem
provenance: published
source: "[[basri2019convergence]]"
locator: "Theorem 2 and Theorem 4"
uses: ["[[Spherical harmonics]]", "[[Frequency of a function]]"]
review: draft
---

For a two-layer ReLU network without a bias term, the expansion of its output in [[spherical harmonics]] has zero coefficients at every odd degree $k\ge3$. On the circle this means that a function such as the third harmonic cannot be represented by the network at all: a fit to data from it uses only even frequencies.

## Proof

The source proves the statement for the circle and for the sphere. Each unit is the positive part of a linear function. Its integral against an odd harmonic of degree at least three vanishes by orthogonality of the harmonics, and a sum of such units preserves this. The second proof uses the Funk-Hecke theorem to show that the kernel of the bias-free network annihilates those harmonics.

## Remarks

Adding a bias term removes the null space. The source's bias-adjusted kernel has nonzero eigenvalues at all frequencies, and the odd frequencies are then learned at a rate similar to the even ones. The vanishing is therefore a property of the bias-free architecture, not of gradient descent.