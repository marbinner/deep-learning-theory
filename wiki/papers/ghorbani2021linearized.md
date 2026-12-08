---
type: paper
title: "Linearized two-layers neural networks in high dimension"
authors: ["Behrooz Ghorbani", "Song Mei", "Theodor Misiakiewicz", "Andrea Montanari"]
year: 2021
venue: "The Annals of Statistics, 49(2), 1029-1054"
arxiv: "1904.12191"
doi: "10.1214/20-aos1990"
summary: Gives sharp high-dimensional asymptotics for linearized two-layer networks and kernel methods, showing that they learn only low-degree polynomial parts of a target unless the sample size grows as a power of the dimension.
review: draft
---

## What it shows

- For narrow random-features and neural-tangent models, the approximation error is asymptotically that of regression on polynomials of a bounded degree: the neural-tangent model with a number of neurons that grows more slowly than a power of the dimension fits polynomials of degree at most one more than that power (Theorems 1 and 2).
- For any rotationally invariant kernel method, if the sample size grows more slowly than a power of the dimension, the generalization error is, up to a relative error that vanishes with the dimension, the squared norm of the part of the target above the corresponding polynomial degree (Theorem 3).
- Kernel ridge regression at a sample size in that range reaches the error of the part of the target above the corresponding degree, for every penalty below an explicit threshold (Theorem 4).
- The neural tangent kernel of a fully connected network with Gaussian initialization is rotationally invariant, so the neural tangent regime cannot beat the trivial predictor on a target with no projection on low-degree polynomials unless the sample size is a power of the dimension (Section 1.4).

## Limits

- The results are asymptotic in the dimension, with the width or sample size a power of the dimension, under uniform inputs on the sphere and regularity or genericity conditions on the activation (Assumptions 1-3).
- They describe approximation and generalization of the linearized models, not finite-width trained networks outside the neural tangent regime.
- The numerical illustrations use shifted ReLU activations and dimensions from 20 to 100.
