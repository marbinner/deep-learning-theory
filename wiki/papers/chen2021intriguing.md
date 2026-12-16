---
type: paper
title: "Intriguing Properties of Contrastive Losses"
authors: [Ting Chen, Calvin Luo, Lala Li]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2011.02803"
summary: "Constructs datasets with explicit competing features and shows that in contrastive learning easy shared features can suppress, and even fully prevent, learning of other shared features."
review: draft
---

## What it shows

- Introduces DigitOnImageNet, MultiDigits and RandBit, three datasets with explicit and controllable competing features shared between augmented views (Section 4.1, Figure 5).
- Reports that on DigitOnImageNet, increasing the number of unique MNIST digits raises linear-evaluation MNIST accuracy while sharply lowering ImageNet accuracy for SimCLR, whereas supervised ResNet-50 is little affected; on MultiDigits a larger digit suppresses the smaller digit's features almost to the level of an untrained network; and on RandBit a few bits of easy-to-learn shared features can completely disable contrastive learning of the RGB features (Sections 4.2–4.4, Figures 6–7 and Table 4). See [[Easy shared features can suppress competing features in contrastive learning]].
- Reports that the same phenomenon occurs for a generalized contrastive loss, larger datasets CIFAR-10 and ImageNet, and that it has little effect on a generative VAE objective (Section 4.4 and Appendix B).

## Limits

- The experiments are for contrastive learning (SimCLR and related losses), not for supervised label prediction; the paper itself notes that the analogous effect in supervised learning is suggested but has a different form (Section 5).
- The paper offers an empirical characterization of feature suppression on constructed datasets and does not prove a general theorem about which of two competing features a network learns.
