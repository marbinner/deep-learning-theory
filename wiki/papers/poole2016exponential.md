---
type: paper
title: "Exponential expressivity in deep neural networks through transient chaos"
authors: ["Ben Poole", "Subhaneil Lahiri", "Maithra Raghu", "Jascha Sohl-Dickstein", "Surya Ganguli"]
year: 2016
venue: Advances in Neural Information Processing Systems 29 (NIPS 2016)
arxiv: "1606.05340"
summary: Introduces the mean-field length and correlation maps of random deep networks, finds an order-to-chaos transition in their signal propagation, and argues that the chaotic phase makes them exponentially more expressive than shallow networks.
review: draft
---

## What it shows

- In the limit of large layer widths, the normalized squared length of an input at a layer obeys a one-dimensional map, and its fixed point is approached within a few layers (Section 2, eq. 3 and fig. 1).
- The correlation between two inputs obeys the correlation map, whose fixed point at a correlation of one is stable when the slope of the map there is below one and unstable above it; the equation that sets that slope to one is therefore an order-to-chaos phase boundary in the plane of weight and bias variances (Section 3, eqs. 5-7).
- In the chaotic phase the Euclidean length of a one-dimensional manifold grows exponentially with depth and its extrinsic curvature approaches a fixed point, so the length of its image under the Gauss map grows exponentially with depth; the transition is therefore also a transition in expressivity (Section 4, eq. 8).
- A shallow network with a monotone activation of bounded dynamic range has curve length at most the number of hidden units times a constant, so its normalized length grows at most as the square root of its width (Section 5, Theorem 1).

## Limits

- The analysis is of random networks at initialization, averaged over the weights in the large-width limit; it is not a statement about trained networks.
- The length and correlation maps are a mean-field approximation, derived by replacing the layer's preactivations with a Gaussian of the same first two moments (Section 2 and Appendix A).
- Theorem 1 bounds the length of a curve in a shallow network; it does not by itself compare the functions that deep and shallow networks compute.
