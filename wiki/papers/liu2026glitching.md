---
type: paper
title: "Grokking or Glitching? How Low-Precision Drives Slingshot Loss Spikes"
authors: [Hanqing Liu, Jianjun Cao, Yuanze Li, Zijian Zhou]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2605.06152"
summary: Attributes slingshot loss spikes and late-stage parameter growth to floating-point absorption in softmax cross-entropy, and proves the training Hessian vanishes at interpolation under cross-entropy.
review: draft
---

## What it shows

- Proves that under cross-entropy loss, if a network converges to an interpolation solution and its derivatives are locally bounded, the largest eigenvalue of the Hessian converges to zero (Theorem A.1): the late-stage instability does not come from a large curvature of the loss landscape.
- Reports that slingshot loss spikes disappear when training or the softmax loss computation is run in float64, and that early edge-of-stability oscillations remain in float64 while the late spikes disappear (Sections 3, 4.2; Appendix A.2).
- Gives a mechanism, Numerical Feature Inflation: in float32, absorption error in the softmax zeroes the correct-class gradient (Softmax Collapse), breaking the zero-sum constraint on the classifier weights; the global classifier mean and feature mean then grow exponentially along anti-parallel directions until the logit margin falls back below the absorption threshold and the loss spikes.
- Reports that increasing the Adam denominator constant to 0.00001 removes the spikes by lowering the upper bound on the effective learning rate (the learning rate divided by that constant), and that replacing Adam by gradient descent with learning rate 100000 immediately after the loss reaches zero triggers a spike at about the same epoch.
- Tests modular division, CIFAR-10 and a language model with cross-entropy loss and zero weight decay, using Adam in the classification runs and AdamW in language modeling; slingshots appear in transformer, MLP, VGG11 and ViT runs and not in ResNet18.

## Limits

- The mechanism is proved under a neural-collapse ansatz (Theorems 3.4, 3.7 and Proposition 3.6) and a locally bounded-derivative condition for the vanishing Hessian; the empirical interventions are run on small algorithmic and vision benchmarks and a nanoGPT model.
- The paper reports that the language-model logit growth is not reduced by float64 because token-frequency imbalance also produces a global mean of the output embeddings, so the numerical account is specific to the balanced-class classification setting it analyses.
- The paper interprets the periodic spikes as an implicit perturbation that moves the model away from its current low-loss state and lets training resume in a different region of the loss landscape, which it says may help the model reach flatter and more generalizable solutions (Section 4.1).
