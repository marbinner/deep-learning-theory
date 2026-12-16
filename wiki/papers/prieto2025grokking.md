---
type: paper
title: "Grokking at the Edge of Numerical Stability"
authors: [Lucas Prieto, Melih Barsbey, Pedro A. M. Mediano, Tolga Birdal]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2501.04697"
summary: Shows that floating-point absorption in softmax cross-entropy (Softmax Collapse) and naive logit scaling after overfitting stop learning without weight decay, and that avoiding them enables grokking.
review: draft
---

## What it shows

- Identifies Softmax Collapse: when the correct-class logit exceeds the others by more than the float32 absorption threshold, the predicted probability of the correct class rounds to one, the loss rounds to zero, and the correct-class gradient rounds to zero; this stops learning on modular arithmetic, sparse parity and MNIST without weight decay (Section 3).
- Reports that float64 softmax delays Softmax Collapse and lets test accuracy rise further, while StableMax cross-entropy avoids it and leads to grokking without weight decay; removing the component of the gradient along the weights leads to generalization without the initial overfitting phase that defines grokking (Sections 3.3, 4.2 and 5).
- Reports that after overfitting under cross-entropy loss, parameter updates align with the direction of the weights, especially in output layers (cosine similarity up to 0.9), scaling logits and weights along the naive loss minimization direction (Section 4.2, Figure 5).
- Notes in Appendix H that slingshots are a different instability from Softmax Collapse, that whether Softmax Collapse causes slingshots is open, and in Appendix I that a large Adam denominator constant can stop learning by dominating the second moment.

## Limits

- The explanation of naive loss minimization is developed for positively homogeneous or approximately homogeneous networks; transformers with biases and skip connections are only approximately covered.
- The claim that slingshots and Softmax Collapse are causally linked is left open, and the paper says the mechanism of slingshots is still unclear.
- The experiments use full-batch training on small algorithmic tasks, an MLP on MNIST and a GPT-2-small and ResNet18 check, with the main interventions run on MLPs and one-layer transformers.
