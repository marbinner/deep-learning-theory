---
type: paper
title: "Scaling Forward Gradient With Local Losses"
authors: [Mengye Ren, Simon Kornblith, Renjie Liao, Geoffrey Hinton]
year: 2023
venue: "International Conference on Learning Representations (ICLR 2023)"
arxiv: "2210.03310"
summary: Reduces the variance of forward-gradient learning with activity perturbations and many local greedy losses, matching backpropagation on MNIST and CIFAR-10 and narrowing the gap on ImageNet.
review: draft
---

## What it shows

- Defines the weight-perturbed forward gradient and an activity-perturbed variant that perturbs the pre-activation of each post-synaptic unit instead of every weight, and proves both are unbiased under independent zero-mean unit-variance perturbations (Section 3.2-3.3, Eqs. (2)-(3); Propositions 1-2; see [[Activity-perturbed forward gradient]]).
- Derives the variance of the two estimators for a batch: for a weight matrix of fan-in by fan-out size, the weight-perturbed variance has a factor of the product of fan-in and fan-out where the activity-perturbed variance has a factor of the fan-out alone, with exact formulas for shared and independent perturbations in Propositions 3-4 and Table 1; see [[Gradient estimation variance]].
- Introduces local greedy losses at block, patch and channel-group boundaries and a LocalMixer architecture; reports that local activity-perturbed forward gradient matches backpropagation on MNIST and CIFAR-10 supervised classification, reaches $26.81\%$ test error against $17.53\%$ for backpropagation on CIFAR-10 contrastive learning, and reaches $58.37\%$ against $36.82\%$ on ImageNet supervised and $73.24\%$ against $55.66\%$ on ImageNet contrastive learning (Tables 3-4, Section 6).
- Reports that the error due to greediness grows as the task becomes more complex and needs more layers to cooperate, while global perturbation learning fails and earlier backprop-free methods perform worse on ImageNet (Section 6).

## Limits

The method still trails backpropagation by a substantial margin on ImageNet, and the paper attributes part of the gap to greedy local losses rather than only to the estimator. The variance formulas still grow with the fan-in or fan-out for a single loss, and the approach needs many local losses and a custom architecture to scale; the paper proves no convergence rate for training deep networks.
