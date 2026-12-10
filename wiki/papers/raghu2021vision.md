---
type: paper
title: "Do Vision Transformers See Like Convolutional Neural Networks?"
authors: ["Maithra Raghu", "Thomas Unterthiner", "Simon Kornblith", "Chiyuan Zhang", "Alexey Dosovitskiy"]
year: 2021
venue: "Advances in Neural Information Processing Systems (NeurIPS) 2021"
arxiv: "2108.08810"
summary: Compares the representation structure of vision transformers and ResNets with centered kernel alignment and finds that transformers have more uniform representations across layers.
review: draft
---

## What it shows

- With centered kernel alignment between every pair of layers of each model, vision transformers show a much more uniform similarity structure, with large similarity between lower and higher layers, while ResNet models show stages with small similarity between lower and higher layers (Section 4, Figure 1).
- In a cross-model comparison, the lower half of the 60 ResNet layers is similar to about the lowest quarter of the transformer layers, and the top half of the ResNet to about the next third of the transformer layers; the final third of the transformer layers is less similar to all the ResNet layers than the rest are (Section 4, Figure 2).
- Lower transformer layers attend both locally and globally, and higher layers attend entirely globally (Section 5, Figure 3). With ImageNet alone rather than JFT-300M pretraining the lower layers of ViT-L/16 and ViT-H/14 do not learn to attend locally, while ViT-B/32 still does (Section 5, Figure 4 and Appendix C, Figure C.5).
- Restricting the first encoder block to its most local attention heads makes its representation more similar to lower ResNet layers, with similarity falling monotonically as more global heads are included (Section 5, Figure 5).
- The skip connection carries most of the information in a transformer: the norm ratio of the skip branch to the long branch is much higher than in a ResNet, and it reverses midway through the network from the class token to the spatial tokens (Section 6, Figure 7). Removing the skip connections of a block partitions the layer similarities on either side of it and costs about 4% accuracy (Section 6, Figure 8).
- Higher layers of a transformer with a class token preserve input spatial location more faithfully than ResNets, and a transformer trained with global average pooling instead localizes less well (Section 7, Figures 9 and 10).
- Lower-layer representations are similar even with 3% to 10% of the pretraining data, while higher layers and larger models need much more data to learn similar representations (Section 8, Figure 12).

## Limits

- CKA summarizes the comparison of two layers into one number, and the authors say that more fine-grained methods may reveal variation that it hides (Section 9).
- The models are the ViT checkpoints of Dosovitskiy et al. and ResNets that follow the implementation changes of BiT, trained on JFT-300M or ImageNet; the paper states no theorem.
- The comparisons are between two model families that also differ in depth and width, and the intervention that removes skip connections is reported for one model family.
