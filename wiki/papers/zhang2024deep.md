---
type: paper
title: "Deep Network Approximation: Beyond ReLU to Diverse Activation Functions"
authors: [Shijun Zhang, Jianfeng Lu, Hongkai Zhao]
year: 2024
venue: "Journal of Machine Learning Research, 25(35):1-39"
arxiv: "2307.06555"
summary: Shows that a rectified-linear network of width N and depth L can be approximated to arbitrary precision by a network with any of a wide set of activation functions, width 3N and depth 2L, and defines the softsign among them.
review: draft
---

## What it shows

- It defines a set of activation functions that includes the rectifier and its variants, the exponential linear units, the sigmoid-weighted units, the sigmoid, the hyperbolic tangent, the arctangent, the softsign, and others, and shows that for any of them a rectified-linear network of a given width and depth can be approximated on any bounded set to arbitrary precision by a network with that activation, at a constant factor larger width and twice the depth (Section 1).
- It lists the softsign among the S-shaped activation functions with particular regularity, and writes it as the input over one plus the absolute value of the input, attributing it to Turian et al. 2009 (Section 1.1 for the categorization, Section 2.3 for the formula).

## Limits

The softsign appears only as one example in a list of activation functions; the paper does not study the softsign itself, its saturation or its gradients, and it gives no experiment with it. The attribution of the softsign to Turian et al. 2009 is the paper's own; the cited work was not opened for the wiki.