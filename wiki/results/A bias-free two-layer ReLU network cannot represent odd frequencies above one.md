---
type: result
summary: In the harmonic expansion of the output of the linear-dynamics two-layer ReLU network on the unit sphere, without a bias term, the coefficients at odd degrees above one vanish, so those frequencies cannot be represented.
rigor: proved
kind: theorem
provenance: published
source: "[[basri2019convergence]]"
locator: "Theorem 2 and Theorem 4 (Sections 4 and 4.2)"
assumes: ["[[Two-layer ReLU network in the lazy regime]]", "[[Gaussian first layer with a fixed second layer of random signs]]"]
independent-of: [target]
uses: ["[[Spherical harmonics]]", "[[Frequency of a function]]"]
review: draft
---

For the [[two-layer ReLU network in the lazy regime|two-layer ReLU network in the lazy regime]] of the source, without a bias term, the expansion of its output $f(x)$ in [[spherical harmonics]] has zero coefficients at every odd degree $k\ge3$: the bias-free network of equation (1) is not universal, and those odd frequencies lie in the null space of its kernel. So a network of this form cannot represent a function whose harmonics at odd degrees above one are not zero. The vanishing of the coefficients is a property of the architecture and holds for any inputs on the unit sphere; the null space of the kernel is a property of the kernel $K^{\infty}$ of (4), whose eigenvectors are the harmonics when the inputs are uniform on the sphere ([[Inputs uniform on the unit sphere]], Section 3.2 and Theorem 1). On the circle the third harmonic is one of these odd frequencies: the source's experiment fits 51 points drawn from $\cos(3\theta)$ with a bias-free two-layer network using only even frequencies, consistent with the theorem, and the fit generalizes poorly between the points.

```quote
Interestingly, as we establish in Theorem 2 below, the bias-free network defined in (1) is not universal as it cannot represent functions that contain odd frequencies greater than one. [...] In the harmonic expansion of $f(\mathbf{x})$ in (1), the coefficients corresponding to odd frequencies $k\geq 3$ are zero. [...] Similar to the case of $\mathbb{S}^{1}$, in the bias free case the odd harmonics with $k\geq 3$ lie in the null space of $K^{\infty}$. [...] The eigenvalues of convolution with $K^{\infty}$ vanish when they correspond to odd harmonics with $k\geq 3$.
```

## Proof

The source proves the statement for the sphere and says that the circle follows by a similar proof. Each unit is the positive part of a linear function. The proof takes first one unit whose weight vector is the last coordinate direction, computes the coefficient of that unit at an odd harmonic of degree at least three, and finds that it is the scaled inner product of the first-order harmonic with a harmonic of degree $k$, which vanishes by orthogonality of the harmonics for every odd $k$ above one; it then says that a general weight vector only rotates the unit and shifts the first-order harmonic, so the vanishing is unchanged, and that the output is a sum of such units, so all of its coefficients at those odd frequencies are zero. The second proof shows that the kernel of the bias-free network annihilates those harmonics: its entry at two inputs is an integral over the sphere of the product of two vector-valued indicator functions, each the indicator that one coordinate direction has a positive product with the input, times the input itself; each coordinate of the product of the odd harmonic with one coordinate of the input has no constant component and is a sum of even harmonics, and the coefficients of the indicator kernel at the even harmonics of frequency above one vanish by symmetry and because the harmonics of positive frequency have mean zero.

## Remarks

- The two conditions in the front matter are the setting of Section 3.1, in which the source states the theorem, and not two claims that the theorem needs. The model of equation (1) is a [[Two-layer ReLU network (definition)|two-layer ReLU network]] without a bias term, of any width $m$, with a [[Gaussian first layer with a fixed second layer of random signs|Gaussian first layer trained from a centred Gaussian and a fixed second layer of random signs]]; the width, the initialization and the distribution of the inputs are nowhere a hypothesis of Theorem 2, and the conditions on the width and on the learning rate that go with the lazy regime belong to the convergence statement that the source quotes from its own reference [2] (lines 102-108). The first half of the statement, the vanishing of the coefficients, is a fact about the architecture alone and the proof of it uses no condition at all beyond each input having norm one; the second half, the null space of $K^{\infty}$, is about the kernel that the setting of Section 3.1 builds, so it is read in that setting. This note therefore keeps the two conditions and says here what they do and do not carry.
- The source states the vanishing of the coefficients with no condition on the distribution of the inputs, and its proof uses only that each input has norm one. Its statement about the null space is about the kernel $K^{\infty}$, whose eigenvalues it computes for inputs uniform on the sphere, so that the harmonics are its eigenvectors ([[Inputs uniform on the unit sphere]]).
- Adding a bias term removes the null space. The source's bias-adjusted kernel has nonzero eigenvalues at all frequencies, and the odd frequencies are then learned at a rate similar to the even ones. The vanishing is therefore a property of the bias-free architecture, not of gradient descent.