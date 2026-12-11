---
type: paper
title: "Transformers without Normalization"
authors:
  - Jiachen Zhu
  - Xinlei Chen
  - Kaiming He
  - Yann LeCun
  - Zhuang Liu
year: 2025
venue: "CVPR 2025"
arxiv: "2503.10622"
summary: Introduces Dynamic Tanh, an elementwise scaled hyperbolic tangent with a learned gain and shift, as a replacement for normalization layers in transformers, and reports that transformers with it match or exceed their normalized counterparts.
review: draft
---

## What it shows

- It observes that in the deeper layer normalization layers of trained ViT, wav2vec 2.0 and DiT models the input-output mappings are tanh-like, S-shaped curves that are mostly linear near zero and squash extreme values, while the earlier layers are mostly linear (Section 3, Figures 2 and 4).
- It defines Dynamic Tanh: a hyperbolic tangent applied to the input scaled by one learned scalar, followed by a learned per-channel gain and a learned per-channel shift, as a drop-in replacement for layer normalization and RMSNorm in transformers (Section 4, Eq. 2).
- It reports that replacing layer normalization or RMSNorm with Dynamic Tanh matches or exceeds the normalized models on ImageNet-1K classification, MAE and DINO self-supervised learning, DiT image generation, LLaMA language models, wav2vec 2.0 speech pretraining, and DNA sequence classification (Section 5, Tables 1 to 6).
- It reports ablations in which replacing the tanh by the identity makes training diverge, and in which removing the learned scalar lowers accuracy, so that both the squashing function and the scalar are needed (Section 6.1, Tables 7 and 8).
- It reports that during training the learned scalar tracks the inverse standard deviation of the input activations, and that after training its final value is strongly correlated with the inverse standard deviation of the input activations (Section 6.2, Figure 8).

## Limits

The evidence is empirical: the paper reports experiments rather than a theorem that a transformer without normalization trains as well as one with it. Its main experiments replace layer normalization or RMSNorm; it states that Dynamic Tanh struggles to replace batch normalization directly in ResNet-50 and VGG19, where accuracy falls (Appendix D, Table 16; Section 9). It also reports no speedup over normalization layers once the models are compiled and optimized (Appendix C, Tables 14 and 15; Section 9).