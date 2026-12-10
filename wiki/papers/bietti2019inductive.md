---
type: paper
title: "On the Inductive Bias of Neural Tangent Kernels"
authors: ["Alberto Bietti", "Julien Mairal"]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1905.12173"
summary: Derives the neural tangent kernel of a convolutional network with general patch extraction and pooling, and bounds how much the kernel mapping changes when the input signal is deformed.
review: draft
---

## What it shows

- Derives the neural tangent kernel of a convolutional network on signals over a grid, with a patch-extraction operator and a linear pooling operator at every layer, and writes the kernel through a hierarchical feature map (Proposition 2, Section 2.2).
- Shows that the kernel mapping of the two-layer ReLU neural tangent kernel is not Lipschitz, and satisfies instead a Hölder-like bound (Propositions 3 and 4, Section 3.1).
- Proves that the kernel mapping of the convolutional neural tangent kernel is stable to deformations: for a continuously differentiable diffeomorphism whose Jacobian is bounded by $1/2$, the change of the feature map is bounded by a sum of a term of order the square root of the deformation size, a term linear in it, and a term proportional to the size of the translation divided by the scale of the last pooling (Proposition 12, Section 4).
- Reports numerically that the kernel mapping of the convolutional neural tangent kernel changes faster under small deformations than the kernel mapping of a convolutional kernel network with the last layer only trained (Section 4, Figure 1).

## Limits

- The stability bound is for continuous square-integrable signals, with an anti-aliasing filter at the input and patch sizes controlled by the scale of the pooling filters (Eq. (13)); it is not a statement about a discrete image of finite size.
- The bound grows with the depth: the smoothness constant of the feature map grows as a polynomial in the depth, and the source notes that its dependence on the depth is poorer than the one of the kernel with fixed earlier layers.
- The approximation properties are proved for the two-layer ReLU kernel only; the source leaves approximation for the deep convolutional case for future work.
