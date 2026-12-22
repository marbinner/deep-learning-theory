---
type: paper
title: "Learning Orthogonal Multi-Index Models Beyond Small Initialization: Incremental Learning, Competitive Dynamics and Symmetry"
authors: [Mo Zhou, Weihang Xu, Simon S. Du, Maryam Fazel]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.10879"
summary: Proves that a wide two-layer network started at ordinary size learns a sum of functions of orthogonal directions in three stages, its mean first, the span of the directions second and the directions last.
review: draft
---

## What it shows

- A two-layer network is trained by gradient flow on a finite Gaussian sample. The target is a sum of one even function over orthonormal directions. The weights start with a norm of about one, so the output of the network is not small at the start. The population loss still falls in stages, by degree: the mean of the target, then its quadratic part, then all higher degrees together: [[From an ordinary initialization a two-layer network learns orthogonal directions in three stages by Hermite degree]] (Theorem 3.1).
- The mechanism differs from the one at small initialization. Once the mean is fitted, the sum of the squared weights is almost fixed. The later stages move this mass, first from irrelevant directions into the span of the target directions, then to units that are aligned with one of them (Sections 1 and 5).
- To control a network of finite width the proof compares it with a network that has the symmetries of the target (Section 6).
- Figure 1 shows the same stages in a run of plain gradient descent, with dimension 100, 20 directions, width 250 and 50,000 examples.

## Limits

- The stages by degree are three. The theorem does not separate the degrees from four on.
- The number of directions lies between about the second and the third power of the logarithm of the dimension. The width is at least the cube of the dimension, and the sample somewhat more than the cube. The authors call these bounds sufficient and not sharp (Section A.2).
- The algorithm is not plain gradient flow. Weight decay is switched off at one point, and in one short interval units with a large norm take steps that are faster by a factor of the width. The authors call this a technical convenience and leave its removal open (Section D.3).
- The directions are orthonormal, their functions are the same and equal the activation of the network, and the inputs are isotropic. An activation that is not even, such as the ReLU, is covered only when the units start in pairs of opposite signs.
