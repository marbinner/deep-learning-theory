---
type: paper
title: "Representation Costs in Data Science: Foundations and the Quasi-Banach Spaces of Deep Neural Networks"
authors: [Greg Ongie, Rahul Parhi]
year: 2026
venue: arXiv preprint
arxiv: "2606.14954"
summary: Defines the representation cost induced by a parameter-space regularizer, constructs the native function space, and proves when parameter-space and function-space problems share infima and minimizers.
review: draft
---

## What it shows

- For a parametric model that maps parameters to functions, with a cost on the parameters, defines the parametric representation cost as the infimum of the cost over the parameters that realize a function, extends it to the ambient space as a lower semicontinuous regularization, and calls the set of functions with finite extended cost the native space (Section 3, Eqs. (3.2)–(3.5)).
- A gauge interpretation: when the parametric cost is absolutely homogeneous of some degree, the extended representation cost is a power of the gauge of the closure of its unit ball (Theorem 3.2).
- A normed structure on the native space: under subadditivity and homogeneity of the cost and a coercivity condition, a power of the representation cost is a norm of exponent at most one, and the native space is a quasi-Banach space (Theorem 3.7, Corollary 3.9).
- Equality of infima and transfer of minimizers between the parameter-space problem of fitting data with a penalty on the parameter cost and the function-space problem of fitting the same data with a penalty on the representation cost, when the data-fidelity term is continuous (Theorem 3.19), and under weaker structural conditions for discontinuous data-fidelity terms (Theorem 3.21).
- The abstract states that for depth-$L$ feedforward ReLU networks with weight decay the representation cost is a power of a quasi-seminorm, and that the native space is quasi-Banach with a nonconvex unit ball when the depth exceeds two.

## Limits

The framework is abstract: the equivalence theorem needs the weak-* continuity of the observation operator, continuity of the data-fidelity term and a positive penalty strength (Theorem 3.19), or a structural condition on the cost for discontinuous data-fidelity terms (Theorem 3.21). Coercivity of the cost, together with lower semicontinuity and coercivity of the data-fidelity term, is what Theorem 3.16 adds for the existence of a minimizer; the paper verifies these hypotheses case by case in later sections. The paper is an arXiv preprint. This note describes Sections 2 and 3, which were read for the statements of this wiki; the depth-$L$ results of Sections 8 and 9 are quoted only as the abstract states them.