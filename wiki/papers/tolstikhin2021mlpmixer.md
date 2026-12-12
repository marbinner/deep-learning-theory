---
type: paper
title: "MLP-Mixer: An all-MLP Architecture for Vision"
authors: [Ilya Tolstikhin, Neil Houlsby, Alexander Kolesnikov, Lucas Beyer, Xiaohua Zhai, Thomas Unterthiner, Jessica Yung, Andreas Steiner, Daniel Keysers, Jakob Uszkoreit, Mario Lucic, Alexey Dosovitskiy]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2105.01601"
summary: "Presents MLP-Mixer, a vision architecture built only from multi-layer perceptrons, whose layers hold token-mixing MLPs applied across the columns of a patch table and channel-mixing MLPs applied across its rows."
review: draft
---

## What it shows

- An architecture that uses neither convolutions nor self-attention performs competitively on image classification when pre-trained on large datasets: MLP-Mixer, whose layers hold one token-mixing MLP and one channel-mixing MLP, attains competitive scores on image classification benchmarks when trained on large datasets, or with modern regularization schemes, at pre-training and inference cost comparable to state-of-the-art models (Abstract; Section 3).
- The two types of MLP layer play the two roles that convolutions and attention play in vision models: the channel-mixing MLPs mix the per-location features and the token-mixing MLPs mix spatial information across patches (Abstract; Section 2).
- Token mixing with a shared MLP keeps the architecture from growing too fast in the hidden dimension `C` or the sequence length `S` and saves memory: the same token-mixing MLP is applied to every column of the patch table, and the source's ablations of the token-mixing MLPs find no noticeable improvement from untied parameters, a gain of less than 1–2% in linear 5-shot top-1 accuracy on ImageNet from reshaping the input by concatenating neighbouring columns, and a gain of 3–4% in top-5 ImageNet accuracy for Mixer-S/32 (and none for the larger scales) from replacing the reshaping with learned projections (Section 2; Appendix A.1).
- The layer is order-sensitive: the source uses no position embeddings because the token-mixing MLPs are sensitive to the order of the input tokens (Section 2).
- The computational cost of the layer grows linearly with the number of input patches, since the token-mixing MLP maps each column of the patch table independently of the others and its hidden width does not depend on the number of patches (Section 2).

## Limits

- The source's own goal is not state-of-the-art results but to show that convolutions and attention are sufficient yet not necessary; the comparisons are with models of comparable pre-training and inference cost and with ViT models of similar scales, and the source claims no better accuracy than the best models of the time (Section 1; Section 3; Table 2 caption; Section 3.2).
- The models need large pre-training data: the source pre-trains on ImageNet and ImageNet-21k, and on JFT-300M "to assess performance at even larger scale" (Section 3); its comparisons show that Mixer has comparable transfer accuracy to state-of-the-art models with similar cost (Table 2 caption; Section 3.1); and its ablations of the token-mixing MLPs were run on Mixer models of various scales pre-trained on JFT-300M (Appendix A.1).