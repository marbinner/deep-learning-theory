---
type: paper
title: "Inductive biases of multi-task learning and finetuning: multiple regimes of feature reuse"
authors: [Samuel Lippl, Jack W. Lindsey]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2310.02396"
summary: Derives penalties for multi-task learning and pretraining followed by fine-tuning in diagonal linear and shallow ReLU networks, identifies a nested feature-selection regime, and tests it in ResNet-18 and ViT experiments.
review: draft
---

## What it shows

- In a diagonal linear network pretrained to zero error on an auxiliary task from infinitesimal weights, then fine-tuned after reinitializing the readout to a fixed scale and rebalancing the pathways so the output is zero, the gradient-flow solution minimizes a separable penalty whose coordinate function is weighted by the magnitude of the auxiliary coefficient plus the squared readout scale (Corollary 2, Section 3.3).
- For a single-output ReLU network whose fine-tuning solution minimizes the squared $\ell_2$ norm of changes from the pretrained first-layer weights and reinitialized readout, the corresponding penalty depends on the pretrained and fine-tuned feature magnitudes and the cosine similarity between their directions (Proposition 3, Section 3.3).
- The paper defines the order of a penalty with respect to the main-task coefficient and its feature dependence with respect to the auxiliary coefficient, and shows that their sum is one for the multi-task and fine-tuning penalties in both architectures (Proposition 4, Section 4.3).
- Experiments with teacher-student diagonal linear and ReLU networks report that pretraining and fine-tuning benefit from sparse and shared features, and that rescaling weights after pretraining can expose a nested feature-selection regime (Sections 4 and 5). ResNet-18 experiments on CIFAR-100 and ImageNet and Vision Transformer experiments report signatures of that regime (Section 5).

## Limits

- The implicit-bias result for diagonal linear networks assumes pretraining from infinitesimal weights and training both stages to zero error, with the predictor reset to zero before fine-tuning (Section 3.3).
- The ReLU penalty is derived from explicit $\ell_2$ regularization on the parameter change from initialization, which the paper describes as a proxy for the implicit bias of gradient descent rather than a characterization of it (Section 3.3).
- The deep-network evidence is empirical, and the paper notes that its analysis does not explain the different rescaling values needed for ResNets and Vision Transformers (Section 6).
