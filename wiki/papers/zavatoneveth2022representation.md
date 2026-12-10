---
type: paper
title: "Asymptotics of representation learning in finite Bayesian neural networks"
authors: [Jacob A. Zavatone-Veth, Abdulkadir Canatar, Benjamin S. Ruben, Cengiz Pehlevan]
year: 2022
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021); Journal of Statistical Mechanics: Theory and Experiment 2022(11), 114008"
arxiv: "2106.00651"
doi: 10.1088/1742-5468/ac98a6
summary: Computes the leading finite-width correction to the kernels and the predictor statistics of a deep Bayesian network by perturbation in the inverse width, and conjectures one form for the correction to every hidden layer kernel.
review: draft
---

## What it shows

- Writes the average feature kernels of a deep Bayesian fully connected network as a perturbation series in the inverse width, with the infinite-width [[neural network gaussian process|neural network Gaussian process]] kernels as the leading term, and gives the correction to the readout kernel in closed form.
- Tests the leading correction against simulation on deep linear fully-connected and convolutional networks, where it agrees quantitatively, and against a three-hidden-layer ReLU network with bottlenecks, where the width dependence the theory predicts for linear networks is seen but the correction itself is not computed in closed form for that activation.
- Conjectures, from the deep linear case and from simulations, that the same correction has one form for every network, with a coefficient built from the variances of the layer kernels.

## Limits

- The corrections are a perturbation series in the inverse width, and the general form of the correction to the hidden layer kernels is a conjecture; the source says its method yields no quantitative bounds on the width dependence of the terms.
- The setting is a network drawn from its prior with Gaussian weights and biases, and a linear readout fitted by a least-squares cost at an inverse temperature whose low-temperature limit interpolates; the paper does not treat trained hidden layers.