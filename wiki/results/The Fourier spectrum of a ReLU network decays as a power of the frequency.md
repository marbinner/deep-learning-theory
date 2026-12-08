---
type: result
summary: The Fourier transform of a ReLU network decays as a power of the frequency, at least as fast as the inverse of the frequency raised to the input dimension plus one in almost every direction.
rigor: proved
kind: theorem
provenance: published
source: "[[rahaman2019spectral]]"
locator: "Theorem 1 and Section 2.2"
uses: ["[[Frequency of a function]]"]
review: draft
---

For a ReLU network with $d$-dimensional input and one output, the Fourier transform $\tilde f(\omega)$ decays as a power of the frequency. For almost every direction it is $O(\lVert\omega\rVert^{-d-1})$ as $\lVert\omega\rVert\to\infty$. In directions orthogonal to faces of the linear regions the decay can be as slow as $O(\lVert\omega\rVert^{-2})$. The numerator of the transform is bounded by the number of linear regions times the Lipschitz constant of the network, a bound that grows with depth and width.

## Proof

In the source, Theorem 1 follows from Lemmas 1 and 2. Lemma 1 expresses the transform of the piecewise-linear network through the transforms of the indicator functions of its linear regions, using Stokes' theorem; Lemma 2 expands the transform of a polytope along its faces. The two give the sum of terms with powers of the frequency and indicate which directions have the slow decay.

## Remarks

The decay rate depends on the direction, so the spectrum is anisotropic: the slow directions are those orthogonal to the faces of the linear regions. The source writes the frequency as `k` and the transform as `\tilde{f}`.