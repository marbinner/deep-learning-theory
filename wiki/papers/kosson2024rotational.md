---
type: paper
title: "Rotational Equilibrium: How Weight Decay Balances Learning Across Neural Networks"
authors: [Atli Kosson, Bettina Messmer, Martin Jaggi]
year: 2024
venue: "International Conference on Machine Learning 2024 (ICML 2024)"
arxiv: "2305.17212"
summary: Derives the steady state that weight decay reaches with gradient noise on scale-invariant weights, the rotational equilibrium, predicts the equilibrium norm and angular update of four optimizers, and reports balanced rotation across layers.
review: draft
---

## What it shows

- For a scale-invariant weight vector trained by an optimizer whose updates are dominated by gradient noise, the expected weight norm and the expected angular update settle at a steady state the source calls the rotational equilibrium (Section 2, Section 3). The derivation is geometric, balancing the total contributions of the gradient and of the decay to the weight magnitude, and the source states that it is an analytically tractable setting rather than a formal analysis of neural network training (Section 3).
- Table 1 collects the predictions for four optimizers under the equilibrium: for SGD with momentum the expected rotation is the square root of twice the product of the learning rate and the decay over one plus the momentum parameter, and the equilibrium norm is the fourth root of the product of the learning rate and the expected squared unit gradient over twice the decay over one minus the momentum parameter; for AdamW the expected rotation is the square root of twice that product times one minus the first momentum over one plus it, and the equilibrium norm is the square root of the learning rate times the dimension over twice the decay (Section 3, Table 1).
- The equilibrium angular update of a scale-invariant layer is set by the learning rate and the decay strength and not by the gradient magnitude, so weight decay equalizes the angular updates of layers whose gradient magnitudes differ: the source reports this balanced rotation on ResNet-50 trained on ImageNet with SGD with momentum and on a weight-standardized GPT-2 trained on OpenWebText with AdamW, where the predicted equilibrium rotation holds for all scale-invariant layers (Section 5, Figure 3).
- Adam with coupled L2 regularization reaches an equilibrium whose angular update does depend on the gradient magnitude, which the source reads as a key difference from AdamW and a possible explanation of why decoupled decay works better for adaptive methods (Section 3.2, Appendix E).
- The source introduces rotational variants of optimizers, wrappers that hold the normalized layers at their equilibrium by construction, and reports that they remove the transient phase so that the learning-rate schedule directly controls the angular update (Section 4).

## Limits

- The analysis assumes updates dominated by gradient noise, a random walk; the source says the predictions hold well empirically but are not a formal capture of the intricacies of neural network optimization (Section 3, Appendix G).
- The experiments measure weight norms and angular updates on two training setups; the link from balanced rotation to final accuracy is argued and measured indirectly (Section 5).
- The momentum handling is through the total update contributions rather than the per-step update, and the source notes that momentum also changes the correlation of the updates over time, which the update size does not capture (Section 2, Appendix L).