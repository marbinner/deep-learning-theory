---
type: paper
title: "Why Gradients Rapidly Increase Near the End of Training"
authors: [Aaron Defazio]
year: 2025
venue: "arXiv preprint arXiv:2506.02285"
arxiv: "2506.02285"
summary: Shows that the rapid rise of the gradient norm near the end of long training runs comes from the interaction of weight decay, normalization and the learning-rate schedule, and corrects it by scaling the decay with the schedule.
review: draft
---

## What it shows

- For a layer whose weights are followed by a normalization operation and trained by stochastic gradient descent with weight decay, the gradient-to-weight ratio of the weights settles at a steady state of the norm recurrence: the square root of twice the decay strength over the learning rate (Section 3, Eq. 1). The steady state is derived from the recurrence for the squared norm under the assumption that the gradient is orthogonal to the weights, and the source reports that on a 100-epoch ImageNet run with a ResNet-50 model the ratios of the normalized layers converge to it from different starting values.
- With a learning-rate schedule the steady state becomes a moving target, proportional to the inverse square root of the learning rate at the current step (Section 3.1, Eq. 2): the ratios track it through a burn-in phase and a stationary phase, and rise rapidly near the end of training, when the schedule drives the learning rate to zero. The source calls the rise "tail blow-up" and reports it on ImageNet with a cosine schedule.
- Under a constant learning rate the gradient-to-weight ratios of all normalized layers converge to the same value, which the source calls layer balancing and reads as the reason one global learning rate can work across layers (Section 3.2). With momentum 0.9 the effective learning rate is the learning rate over one minus the momentum factor, and the prediction still tracks the ratios (Section 3.1).
- For AdamW, without momentum, the same argument in the weighted norm of Adam gives the same steady state, and the layer-wise infinity norms of the weights balance at the square root of the learning rate over twice the decay (Section 4, Section 4.2). With the decay inside Adam's normalization the derivation fails and the layers no longer balance at a common ratio; the source conjectures that this lack of balance is a major factor in the performance difference between Adam and AdamW (Section 4.1).
- Scaling the decay of the normalized layers by the learning rate over its maximum along the schedule (the SGDC and AdamC corrections, Section 5) holds the steady state at a constant value and removes the end-of-training rise of the gradient norm. The corrections are validated on a 200B-token run of a 120M-parameter Llama-3-architecture language model on FineWeb-Edu and on ImageNet training of a ResNet-50 model, with a learning-rate sweep for each optimizer (Section 6): the corrected runs reach notably lower loss on the language model and eliminate the rapid end-of-training increase of the gradient norm on ImageNet.

## Limits

- The steady-state derivation assumes a steady state exists in a noisy, non-stationary system; the source says so itself and rests its predictiveness on experiments (Section 3).
- The AdamW analysis assumes no momentum and that Adam's preconditioner changes slowly enough to be constant at the steady state (Section 4); the infinity-norm balance is "approximated in a non-rigorous fashion" through Hölder's inequality (Section 4.2).
- The experiments are two: one image classifier and one small language model; on ImageNet the gradient norm keeps a slow upward trend that the correction does not remove (Section 6).
- The paper is a short note by one author, first version June 2025; its theory addresses one component of the gradient-norm behaviour and leaves the remaining drift open (Conclusion).