---
type: paper
title: "Understanding Masked Autoencoders via Hierarchical Latent Variable Models"
authors:
  - "Lingjing Kong"
  - "Martin Q. Ma"
  - "Guangyi Chen"
  - "Eric P. Xing"
  - "Yuejie Chi"
  - "Louis-Philippe Morency"
  - "Kun Zhang"
year: 2023
venue: "Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR), 7918–7928"
arxiv: "2306.04898"
summary: "Formulates masked autoencoders on a hierarchical latent-variable process, proves that the encoder recovers each mask's minimal shared latent set, and varies masking ratio and patch size on ImageNet-1K."
review: draft
---

## What it shows

- Formulates images with a hierarchical latent-variable directed acyclic graph whose observable pixels have no direct edges between them and whose structural functions are invertible (Assumption 1, Section 2.1).
- Proves that for each mask `m` there is a unique minimal subset `c` of latent variables that captures all information shared between the masked and visible parts and has no other dependence on the mask-specific part (Theorem 1, Section 2.3).
- Proves that under an invertibility condition on the masked autoencoder encoder and decoder (Assumption 2), the encoder trained with the MAE squared reconstruction objective recovers the shared latent variables `c` up to a one-to-one mapping (Theorem 2, Section 2.3).
- Shows theoretically through Algorithm 1 that the masking ratio and patch size determine which level of the latent hierarchy is shared, with extreme masking ratios leading to low-level representations (Section 2.3).
- Reports experiments on ImageNet-1K with a ViT-Base masked autoencoder following the MAE recipe, varying masking ratio in $\{0.1,0.25,0.5,0.75,0.9\}$ and patch size in $\{8,16,32\}$ for 800 epochs: moderate masking ratios up to $0.75$ and larger patch sizes give better high-level reconstruction similarity and linear probing, while extreme ratios $0.1$ and $0.9$ capture more low-level pixel information and hurt linear probing and robustness (Sections 3.1–3.5 and Appendix C).

## Limits

- The identifiability theorems assume invertible structural functions in the data-generating process and a highly constrained masked-autoencoder encoder-decoder mapping (Assumptions 1 and 2); they do not cover standard finite-capacity deep networks.
- The empirical studies use one architecture family (ViT-Base) and one pre-training dataset (ImageNet-1K), with linear probing, reconstruction metrics, attention visualizations, shape bias and transfer as the measures of representation level.
