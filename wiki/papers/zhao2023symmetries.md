---
type: paper
title: "Symmetries, Flat Minima, and the Conserved Quantities of Gradient Flow"
authors: [Bo Zhao, Iordan Ganev, Robin Walters, Rose Yu, Nima Dehmamy]
year: 2023
venue: "International Conference on Learning Representations (ICLR 2023)"
arxiv: "2210.17216"
summary: Gives a general framework of continuous symmetries of the parameter space, derives conserved quantities of gradient flow from infinitesimal symmetries, and shows they parametrize flat minima.
review: draft
---

## What it shows

- A group action on the parameter space that leaves the loss invariant carries every critical point to other critical points, so the minima form extended flat directions (Definition 3.1 and Proposition 3.2).
- The equivariance of the activation function between two successive layers gives a large class of such symmetries, with the general linear group for linear networks and positive rescalings for homogeneous activations such as ReLU (Section 3.3, Examples 3.2 and 3.3).
- The gradient of the loss is pointwise orthogonal to the infinitesimal action of the symmetry's Lie algebra (Proposition 3.4), and each element of the Lie algebra gives a conserved quantity of gradient flow, the inner product of the parameters with their image under the infinitesimal action (Proposition 5.1).
- For a linear two-layer network the difference of the two Gram matrices of the two layers is conserved componentwise, and for a homogeneous activation the diagonal of the corresponding difference of the Gram matrices is conserved, up to a factor that is the degree of homogeneity (Examples 5.2 and 5.3).
- The conserved quantities change when a symmetry is applied, so they give coordinates along the flat minima, and common initializations keep them in a small range, so gradient flow explores only a small part of the minimum (Section 5 and Section 6).
- For radial rescaling activations, whose symmetry algebra is antisymmetric, no conserved quantity of this form exists; instead the gradient flow curves satisfy a differential equation that cancels the angular momenta of the rows of the first weight matrix and of the columns of the second (Theorem 5.2).

## Limits

The conserved quantities are exact for gradient flow; under discrete gradient descent they drift, and the source bounds the drift by the square of the learning rate in the two-layer linear case. The derivation of conserved quantities from the infinitesimal action fails for antisymmetric generators such as rotations. The nonlinear, data-dependent symmetries of Section 4 are guaranteed to leave the loss unchanged for a batch of one example.