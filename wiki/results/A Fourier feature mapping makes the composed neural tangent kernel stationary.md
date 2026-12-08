---
type: result
summary: A Fourier feature mapping makes the kernel induced by the input mapping, and the neural tangent kernel composed with it, stationary, with a bandwidth set by the frequencies of the mapping.
rigor: proved
kind: proposition
provenance: published
source: "[[tancik2020fourier]]"
locator: "Section 4, Equations (5) to (8)"
review: draft
---

A Fourier feature mapping sends each input through a fixed set of sinusoids with chosen frequencies and amplitudes. The kernel induced by this mapping depends only on the difference of its two inputs, and the neural tangent kernel of the MLP composed with the mapping is therefore stationary. Its bandwidth is set by the frequencies of the mapping: raising the frequency scale widens the composed kernel.

## Proof

In the source, by expanding the cosine of a difference. Equation (6) shows that the feature kernel is a sum of cosines of the frequency vector applied to the difference of the inputs, and Equation (8) composes it with the neural tangent kernel.

## Remarks

A stationary kernel acts as a convolution over the input domain, so its spectrum controls which frequencies the network can fit. The paper tunes the scale of the frequencies on held-out data; too wide a kernel overfits.