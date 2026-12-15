---
type: paper
title: "Integer Quantization for Deep Learning Inference: Principles and Empirical Evaluation"
authors: [Hao Wu, Patrick Judd, Xiaojie Zhang, Mikhail Isaev, Paulius Micikevicius]
year: 2020
venue: arXiv preprint
arxiv: "2004.09602"
summary: "An evaluation of integer quantization for inference: the affine scheme and its granularity, 8-bit post-training and quantization-aware training on image, speech and language networks, and partial quantization of the most sensitive layers."
review: draft
---

## What it shows

- Reviews the affine quantization scheme and its two choices — the range of the real values the quantizer covers, and the granularity at which one quantizer serves a tensor, per tensor or per channel — and the cost of the map to and from the integer domain (Sections 3.1 to 3.3).
- Evaluates post-training quantization of the computationally heavy layers of convolutional, recurrent and attention networks to 8-bit integer weights and activations, with calibration from a sample dataset and no training, and reports the relative accuracy change of each network against its floating-point accuracy (Sections 4 and 5, Tables 3 to 5).
- Reports that following its recommended workflow — post-training quantization, then partial quantization where that is not enough, then quantization-aware fine-tuning — every model it studied reaches an accuracy that matches or is within 1% of the floating-point one, including the networks it names as hard to quantize, MobileNets and BERT (Section 6, Section 7).
- Proposes partial quantization as the simplest way to recover accuracy: quantize one layer at a time, evaluate the accuracy, and leave the most sensitive layers in floating point until the accuracy is what is wanted; on EfficientNet b0, whose 8-bit accuracy is 72.06 against 76.85 in floating point, skipping the 10 most sensitive of its 82 convolutional layers gives 76.35 (Section 5.1, Table 6).
- Reports that on BERT-large the one-at-a-time sensitivity analysis identifies no small subset of layers: its accuracy falls from 91.01 to 85.92 under 8-bit post-training quantization, and 141 of its 244 layers have to be left in floating point to reach 90.41, which the source reads as a case in which this method cannot find a small set of layers and quantization-aware training is needed (Section 5.1, Table 6).

## Limits

- The measurements are of 8-bit integer quantization on the paper's own calibration and pipeline, on the models it lists in Table 2; they say nothing about other bit-widths or other quantizers.
- The paper states the scheme and measures the accuracy; it proves no bound on the loss that quantization adds, and its account of partial quantization is that a few layers hold most of the drop, which it establishes by the one-at-a-time experiment and not by an argument about the composition of the errors of the layers.