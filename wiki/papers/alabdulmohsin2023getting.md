---
type: paper
title: "Getting ViT in Shape: Scaling Laws for Compute-Optimal Model Design"
authors: [Ibrahim Alabdulmohsin, Xiaohua Zhai, Alexander Kolesnikov, Lucas Beyer]
year: 2023
venue: "37th Conference on Neural Information Processing Systems (NeurIPS 2023)"
arxiv: "2305.13035"
summary: Derives a scaling strategy that jointly optimizes the shape of a vision transformer, width, depth and MLP dimension, for a given compute, and shows the shape-optimized SoViT-400m/14 matches models more than twice its size.
review: draft
---

## What it shows

- Introduces a recipe for optimizing several shape dimensions of a network jointly, width, depth and MLP dimension, from a small number of experiments, and applies it to vision transformers pretrained on JFT-3B (Sections 3 and 4).
- Reports that the shape-optimized model SoViT-400m/14, with a width of 1152, depth 27 and MLP dim 4304 and a patch size fixed at $14\times 14$, matches the performance of much larger models at equal compute: 90.3% fine-tuning accuracy on ILSVRC2012, surpassing ViT-g/14 and approaching ViT-G/14 under identical settings, with less than half the inference cost (Section 1, Figure 2, Table 1).
- Reports that the optimal shape scales the MLP dimension faster than the depth, which scales faster than the width, and that compute-optimal vision transformers are smaller than previously used (Section 1, Figure 1).
- Evaluates SoViT-400m/14 on few-shot and linear-probe classification, zero-shot transfer, image-language multitasking (captioning, OCR, question answering) and panoptic segmentation, pretrained on 40 billion examples, 9T GFLOPs and 230K TPUv3 core-hours (Section 5).
- Reports that flexifying the patch size of SoViT-400m/14 to arbitrary sequence lengths does not limit its performance (Section 5.5, Figure 7).

## Limits

- The scaling strategy is empirical: it fits power laws to a small number of pre-training runs and extrapolates, and no theorem is proved that the extrapolated shape is optimal.
- The models are pretrained on JFT-3B, a proprietary dataset, and the comparisons are at the compute budgets and model sizes the paper runs.
- The paper does not train on image-text data for pre-training itself; its contrastive tuning experiments (Section 5.2) fine-tune the pretrained encoder with a frozen image tower.