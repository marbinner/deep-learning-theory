---
type: paper
title: "CogView: Mastering Text-to-Image Generation via Transformers"
authors:
  - Ming Ding
  - Zhuoyi Yang
  - Wenyi Hong
  - Wendi Zheng
  - Chang Zhou
  - Da Yin
  - Junyang Lin
  - Xu Zou
  - Zhou Shao
  - Hongxia Yang
  - Jie Tang
year: 2021
venue: "Advances in Neural Information Processing Systems 34"
arxiv: "2105.13290"
summary: "The CogView transformer for text-to-image generation and the techniques that stabilize its pre-training: Precision Bottleneck Relaxation and Sandwich LayerNorm, a layer normalization at the end of each residual branch."
review: draft
---

## What it shows

- Sandwich LayerNorm (Sandwich-LN), introduced in Section 2.4: a layer normalization added at the end of each residual branch, on top of the pre-normalization that was the default, so that the scale of the input values of each layer stays within a reasonable range. It is proposed against the value explosion in the deep layers, where a layer normalization's output is basically proportional to the square root of the hidden size, and where, if input values in some dimensions are obviously larger than the others — which the source says is true for transformers — the output values in these dimensions reach $10^{1}$ to $10^{2}$, are magnified in the residual branch and added back to the main branch, and the aggravation repeats in the next layer.

- The stabilization as a whole: PB-relax and Sandwich-LN eliminate the overflow in forwarding (NaN losses), let CogView be trained with almost FP16, and stabilize the training of CogView and of an 8.3B-parameter CogView-large (Section 1; Section 2.4, "Discussion").
- CogView itself: a 48-layer unidirectional transformer of hidden size 2560 and 40 attention heads, 4 billion parameters in all, pretrained on 30 million Chinese text-image pairs, with state-of-the-art FID on blurred MS COCO, outperforming previous GAN-based models and DALL-E (Section 2.3; Section 4.1, Table 1).

## Limits

The evidence for Sandwich-LN is a 500M-parameter training run in which the paper reports the influence on convergence as negligible, and toy experiments of 64 layers with a large learning rate and a small batch size that simulate the value explosion and that PB-relax with Sandwich-LN stabilize (Section 2.4, "Toy Experiments"). The paper states the design without a formula and compares it with Post-LN and Pre-LN only in a figure of placements; it does not analyse the variance of the hidden states, and the comparison with the other placements belongs to [[kim2025peri]], which credits this paper with introducing the placement in the vision domain.