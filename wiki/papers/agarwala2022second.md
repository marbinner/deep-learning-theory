---
type: paper
title: "Second-order regression models exhibit progressive sharpening to the edge of stability"
authors: [Atish Agarwala, Fabian Pedregosa, Jeffrey Pennington]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2210.04860"
summary: Introduces regression models whose prediction is quadratic in the parameters, proves that a two-parameter case sharpens to the edge of stability, and argues that the phenomenon is not specific to neural networks.
review: draft
---

## What it shows

- A second-order regression model is one whose output is a quadratic function of the parameters; with the squared loss this is the next-simplest class after the linearized neural tangent kernel.
- For a one-dimensional output and two parameters, the output is half the difference of a quadratic form and a constant, so the loss is a quartic function of the parameters. With one small negative eigenvalue and one positive eigenvalue of the curvature matrix and the constant zero, the model provably approaches the edge of stability: the largest NTK eigenvalue converges to a value within a constant times the magnitude of the negative eigenvalue below two over the step size.
- With two eigenvalues of equal magnitude and opposite sign, and the constant zero, the same model is equivalent to a one-hidden-layer linear network with one training point, the catapult model of Lewkowycz et al.; the curvature then moves away from four over the step size, and the paper reports that the model shows neither progressive sharpening nor edge-of-stability behaviour.
- In the general model, with random rotationally invariant initialization, the expected first derivative of the largest NTK eigenvalue at initialization is zero and the second derivative is positive, so progressive sharpening is generic; at large output variance the dynamics becomes non-linear and settles near two over the step size.
- In a two-hidden-layer tanh network trained on 5000 CIFAR-10 examples, the largest NTK eigenvalue shows the same sharpening and edge-of-stability pattern, with several crossings of two over the step size.

## Limits

- The proof of edge-of-stability behaviour is for a two-parameter, one-output model with a tuned spectrum and the constant zero; the higher-dimensional case is argued numerically.
- The model is a second-order expansion of a network in its parameters, so the third and higher derivatives are set to zero; the paper reports that a quadratic expansion of a real network captures the first return to $2/\eta$ but not the period and magnitude of later oscillations.
- The paper studies gradient descent and gradient flow with the squared loss; it does not treat classification losses or adaptive optimizers.
- The paper appeared at ICML 2023 (PMLR 202:169-195).
