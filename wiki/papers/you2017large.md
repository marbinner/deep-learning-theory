---
type: paper
title: "Large Batch Training of Convolutional Networks"
authors: [Yang You, Igor Gitman, Boris Ginsburg]
year: 2017
venue: "arXiv preprint"
arxiv: "1708.03888"
summary: Proposes LARS, which gives each layer of a convolutional network its own learning rate proportional to its weight norm over the gradient norm, and scales ResNet-50 to batch 32k with a 0.7% loss in accuracy.
review: draft
---

## What it shows

- Proposes **LARS**, [[LARS]]: an algorithm that gives each layer $l$ its own local learning rate $\lambda^{l} = \eta \lVert w^{l} \rVert / \lVert \nabla L(w^{l}) \rVert$, so that the magnitude of the update of each layer is controlled with respect to the weight norm (Equations 4-5, Section 4), extended for SGD with a weight-decay term in Equation 6, and used with heavy-ball momentum in Algorithm 1.
- States two differences from adaptive algorithms such as Adam and RMSProp: LARS uses a separate learning rate for each layer and not for each weight, which the authors say leads to better stability; and the magnitude of the update is controlled with respect to the weight norm for better control of training speed (Section 1).
- Measures the ratio of the norm of the layer weights to the norm of the gradient and finds it varies greatly between layers of Alexnet-BN, from 5.76 for the first convolutional layer to 1345 for the last fully connected one, which the authors take as the reason for a separate learning rate per layer (Table 2, Section 4).
- Scales ResNet-50 with batch size 32k with almost the same accuracy as the baseline, a loss of 0.7% (Table 4, Section 5); Alexnet-BN with batch 8k is within 0.1% of its baseline, 60.1 against 60.2 (Table 3), and with batch 32k loses 2.6% in accuracy, which training for longer recovers (Section 6).

## Limits

The results are measurements on Alexnet, Alexnet-BN and ResNet-50 on ImageNet with SGD with momentum, at the batch sizes and epochs of the paper; the accuracy figures are not theorems. The paper does not prove that LARS trains without loss above batch 32k, and says training above 32k without accuracy loss is still an open problem (Section 7).
