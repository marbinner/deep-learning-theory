---
type: paper
title: "Fine-Grained Analysis of Optimization and Generalization for Overparameterized Two-Layer Neural Networks"
authors: ["Sanjeev Arora", "Simon S. Du", "Wei Hu", "Zhiyuan Li", "Ruosong Wang"]
year: 2019
venue: "International Conference on Machine Learning (ICML 2019)"
arxiv: "1901.08584"
summary: "Gradient descent on a randomly initialized overparameterized two-layer ReLU network learns polynomial targets of degree one or two in linear forms."
review: draft
---

## What it shows

- Analyzes optimization and generalization of a two-layer ReLU network trained by randomly initialized gradient descent through the neural tangent kernel, with a convergence rate and a generalization bound controlled by the norm of the labels in the inverse of the limiting kernel matrix (Theorems 4.1 and 5.1, Sections 4 and 5).
- Shows that the target is a single monomial — a power, with the power one or twice a positive integer, of a linear form — times a coefficient, that its kernel norm is bounded by three times the power times the coefficient times the norm of the direction of the linear form raised to the power, and so it is provably learnable with a number of samples of order the square of that bound divided by the squared error (Theorem 6.1, Section 6).
- Extends the bound to sums of such polynomials, Corollary 6.2, and reads it as a smoothness requirement weaker than that of Allen-Zhu et al. (2018a), with examples for linear, quadratic and cosine functions and a not-so-smooth function (Examples 6.1 to 6.4).

## Limits

The analysis is for the neural tangent kernel regime of overparameterized two-layer networks: the width enters the bounds and the network stays close to its initialization. The learnable class is polynomials of degree one or two in linear forms and their sums; the bound is a sufficient condition on the target, not a characterization of what the network can learn. The paper states no result about graph-structured data or about reasoning tasks.