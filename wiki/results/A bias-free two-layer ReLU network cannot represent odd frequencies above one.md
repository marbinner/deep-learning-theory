---
type: result
summary: In the harmonic expansion of the output of the linear-dynamics two-layer ReLU network on the unit sphere, without a bias term, the coefficients at odd degrees above one vanish, so those frequencies cannot be represented.
rigor: proved
kind: theorem
provenance: published
source: "[[basri2019convergence]]"
locator: "Theorem 2 and Theorem 4"
assumes: ["[[Inputs uniform on the unit sphere]]", "[[Two-layer ReLU network in the lazy regime]]", "[[Gaussian first layer with a fixed second layer of random signs]]"]
uses: ["[[Spherical harmonics]]", "[[Frequency of a function]]"]
review: draft
---

For a [[two-layer ReLU network in the lazy regime|two-layer ReLU network in the lazy regime]] without a bias term, with [[inputs uniform on the unit sphere]], the expansion of its output in [[spherical harmonics]] has zero coefficients at every odd degree $k\ge3$. On the circle the third harmonic is one of these odd frequencies: the source's experiment fits 51 points drawn from $\cos(3\theta)$ with a bias-free two-layer network using only even frequencies, consistent with the theorem, and the fit generalizes poorly between the points.

## Proof

The source proves the statement for the sphere and says that the circle follows by a similar proof. Each unit is the positive part of a linear function. Its integral against an odd harmonic of degree at least three vanishes by orthogonality of the harmonics, and a sum of such units preserves this. The second proof uses the Funk-Hecke theorem to show that the kernel of the bias-free network annihilates those harmonics.

## Remarks

- The theorem is stated for the network of equation (1) of the source: a [[two-layer ReLU network in the lazy regime|two-layer ReLU network in the lazy regime]], with a [[Gaussian first layer with a fixed second layer of random signs|Gaussian first layer and a fixed second layer of random signs]]. It is a statement about the harmonic expansion of the function that this network computes, not about every bias-free two-layer ReLU network of arbitrary width and initialization.
- Adding a bias term removes the null space. The source's bias-adjusted kernel has nonzero eigenvalues at all frequencies, and the odd frequencies are then learned at a rate similar to the even ones. The vanishing is therefore a property of the bias-free architecture, not of gradient descent.