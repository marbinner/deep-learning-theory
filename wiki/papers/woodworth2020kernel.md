---
type: paper
title: "Kernel and Rich Regimes in Overparametrized Models"
authors: ["Blake Woodworth", "Suriya Gunasekar", "Jason D. Lee", "Edward Moroshko", "Pedro Savarese", "Itay Golan", "Daniel Soudry", "Nathan Srebro"]
year: 2020
venue: "Proceedings of the 33rd Conference on Learning Theory (COLT 2020), PMLR 125:3635-3673"
arxiv: "2002.09277"
summary: Shows for homogeneous models that the scale of initialization, not only the width, decides between the kernel regime and a rich regime with a different implicit bias.
review: draft
---

## What it shows

- For a model that is homogeneous of a fixed degree, initialized at a scale, the tangent kernel at initialization scales as a power of that scale; as the scale grows, the dynamics converge to kernel gradient flow with the kernel at the base initialization (Section 3).
- For a diagonal two-layer linear model with squared parameterization, gradient flow from a symmetric initialization at scale minimizes an explicit regularizer subject to interpolation (Theorem 1). That regularizer is proportional to a weighted squared Euclidean norm as the scale grows and to the $\ell_1$ norm as the scale vanishes (Section 4, Theorem 2).
- In high-dimensional sparse regression the kernel-regime solution needs on the order of $d$ samples to generalize, while the rich-regime solution needs on the order of the number of nonzero entries of the target times $\log d$ (Section 4).
- Experiments on deep ReLU networks show the same qualitative transition between the regimes (Section 7).

## Limits

- The exact statements are for the diagonal linear model and for homogeneous models; the evidence for deep networks is empirical.
- Approximating the rich limit can require an exponentially small initialization scale (Theorem 2 and Lemma 2), which makes it hard to reach in practice.
