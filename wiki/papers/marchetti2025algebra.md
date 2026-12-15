---
type: paper
title: "Algebra Unveils Deep Learning -- An Invitation to Neuroalgebraic Geometry"
authors: [Giovanni Luca Marchetti, Vahid Shahverdi, Stefano Mereta, Matthew Trager, Kathlén Kohn]
year: 2025
venue: "International Conference on Machine Learning (ICML) 2025"
arxiv: "2501.18915"
summary: "Surveys neuroalgebraic geometry: the study of the function spaces of parametric models as algebraic or semialgebraic varieties, their dimension, degree, singularities, fibers and critical points."
review: draft
---

## What it shows

- The neuromanifold of a parametric model is the image of its parametrization map (Definition 3.1); see [[Neuromanifold (definition)]].
- For algebraic models, whose functions are polynomial in parameters and inputs, the neuromanifold lies in a finite-dimensional linear space of functions and is semialgebraic by the Tarski--Seidenberg theorem; polynomial activations are the main examples, including monomial MLPs, linear networks (determinantal varieties), polynomial CNNs (Segre--Veronese varieties) and linear attention (Section 3.1).
- Dimension and degree bound covering numbers and tubular volumes, connecting expressivity to sample complexity (Section 4.1); singularities create larger Voronoi cells and attract training dynamics, and frequently correspond to subnetworks (Section 4.2).
- Fibers of the parametrization encode identifiability and determine the dimension of the neuromanifold through the fiber-dimension theorem (Section 4.3); pure and spurious critical points, the Euclidean distance degree, and data discriminants organize the loss landscape (Section 4.4).
- The survey describes extensions to piecewise-polynomial and ReLU models through tropical geometry and polynomial approximation (Section 5).

## Limits

- The strongest tools require an algebraic model, so they apply to a general activation only after approximation by algebraic models or through extensions such as tropical geometry (Section 5).
- The survey notes open questions including the characterization of spurious critical points for attention (Section 4.4) and extensions to architectures such as skip connections and graph neural networks (Section 6).
- The survey is an invitation and overview; theorems are attributed to the original papers rather than proved there.
