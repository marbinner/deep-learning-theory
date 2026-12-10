---
type: paper
title: "How Does Batch Normalization Help Optimization?"
authors:
  - Shibani Santurkar
  - Dimitris Tsipras
  - Andrew Ilyas
  - Aleksander Madry
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1805.11604"
summary: Argues that batch normalization helps optimization by smoothing the loss landscape rather than by reducing internal covariate shift, with measurements on VGG and deep linear networks and two per-layer theorems.
review: draft
---

## What it shows

- It defines internal covariate shift as the change in a layer's gradient caused by updates to the preceding layers (Definition 2.1) and measures it in VGG networks on CIFAR-10 and in 25-layer deep linear networks; the networks with batch normalization show a shift that is similar to or larger than that of the networks without it (Section 2.2, Figure 3).
- It injects time-varying noise after the batch-normalization layers, which destroys the stability of the layer-input distributions, and finds that training performance is almost unchanged (Section 2.1, Figure 2).
- It proves that, for an arbitrary linear layer followed by batch normalization in an otherwise identical network, the squared norm of the loss gradient with respect to the layer's pre-normalization outputs is bounded by that of the unnormalized network, up to a factor fixed by the layer's gain and the standard deviation of its outputs, minus two non-negative terms (Theorem 4.1).
- It proves a corresponding bound on the quadratic form of the loss Hessian along the gradient, which is the second-order smoothness of the landscape (Theorem 4.2).
- It reports that other normalization schemes that divide by the mean absolute value or by a norm of the activations have a similar smoothing effect and comparable training performance (Section 3.3).

## Limits

The theorems are per layer and about the activations, not about the whole parameter space or about convergence: the loss may contain further nonlinear layers after the normalized one, and the gain and the shift are held constant in the analysis. The experiments are a VGG-like network on CIFAR-10 and a 25-layer deep linear network on synthetic Gaussian data, trained with stochastic gradient descent and full-batch gradient descent respectively (Appendix A.1); the paper reports no controlled experiments on other architectures, and it says that ResNets were left out because they already share benefits with batch normalization. The claim that smoothing is the mechanism is supported by the measurements and the two bounds, not by a theorem that identifies it as the only cause.
