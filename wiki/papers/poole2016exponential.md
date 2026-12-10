---
type: paper
title: "Exponential expressivity in deep neural networks through transient chaos"
authors: [Ben Poole, Subhaneil Lahiri, Maithra Raghu, Jascha Sohl-Dickstein, Surya Ganguli]
year: 2016
venue: Advances in Neural Information Processing Systems 29 (NeurIPS) 2016
arxiv: "1606.05340"
summary: Derives a mean-field theory of signal propagation through wide random networks, identifies an order-to-chaos transition, and links the chaotic phase to exponential expressivity with depth.
review: draft
---

## What it shows

- For a fully connected network with independent Gaussian weights of variance `sigma_w^2 / N_{l-1}` and Gaussian biases of variance `sigma_b^2`, in the limit of large layer widths, the squared length of an input and the inner product of two inputs obey the length map of Section 2, Eq. (3), and the correlation map of Section 3, Eq. (5).
- The correlation map has a fixed point at `c^* = 1` whose stability is decided by the slope `chi_1` of Eq. (7) at that point; `chi_1 < 1` gives an ordered phase in which nearby inputs converge, and `chi_1 > 1` a chaotic phase in which they separate (Section 3).
- The curve `chi_1(sigma_w, sigma_b) = 1` is a phase boundary in the plane of weight and bias variances; for fixed finite bias variance, increasing the weight variance crosses from an ordered phase through an intermediate regime with `0 < c^* < 1` to maximal decorrelation at `c^* = 0` (Section 3).
- In the chaotic phase the Euclidean length of a curve grows exponentially with depth, and its extrinsic curvature is maintained rather than lost, so the Gauss-map length grows exponentially with depth; a shallow network with a monotone activation of bounded range cannot exceed a bound linear in its width (Sections 4 and 5, Theorem 1).
- Random deep networks in the chaotic phase therefore compute functions of exponentially growing global curvature, and a subset of the principal curvatures of their decision boundaries grows exponentially with depth (Sections 5 and 6).

## Limits

- The signal-propagation results are mean-field results in the large-width limit; the source says the framework applies broadly to nonlinearities but the quantitative checks use `tanh` networks with 1000 hidden units (Section 2 and Figures 1 to 4).
- The depth evolution is called transient chaos: the chaotic dynamics is truncated at a finite depth, and the paper's statements are about that finite-depth transient, not about a limit of infinite depth (Section 3).
- The expressivity statements concern random networks at initialization; the paper does not claim that trained networks retain the same curvature growth.
- The bound for shallow networks assumes a monotonically non-decreasing activation with bounded dynamic range and a bound on how often one-dimensional projections of the input curve change sign (Theorem 1).
