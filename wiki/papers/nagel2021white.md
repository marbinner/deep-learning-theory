---
type: paper
title: "A White Paper on Neural Network Quantization"
authors: [Markus Nagel, Marios Fournarakis, Rana Ali Amjad, Yelysei Bondarenko, Mart van Baalen, Tijmen Blankevoort]
year: 2021
venue: "arXiv preprint"
arxiv: "2106.08295"
summary: A survey of post-training quantization and quantization-aware training for neural networks, with the uniform affine quantization scheme, the standard pipelines for both regimes, and their accuracy on image and language models.
review: draft
---

## What it shows

- Defines uniform affine quantization by a scale, a zero-point and a bit-width, with a round-to-nearest step and a clamp to the integer grid, and gives the rounding and clipping errors of the scheme (Section 2.2).
- Describes post-training quantization as converting a trained floating-point network into a fixed-point one with little or no data and no end-to-end training, and gives a standard pipeline of range setting, cross-layer equalization, bias correction and AdaRound for it (Section 3).
- Reports that 8-bit quantization of weights and activations with its post-training pipeline stays within $0.7\%$ of floating-point accuracy on the vision models and on BERT-base that it evaluates, and that 4-bit weights lose more, especially in networks with depth-wise separable convolutions (Section 3.6 and Table 6).
- Describes quantization-aware training as training with the quantization operation simulated in the forward pass, approximating the gradient of the rounding operator by the straight-through estimator, and reports 4-bit weight quantization within about $1.5\%$ of floating-point accuracy with per-channel weight quantization, against about $4\%$ for EfficientNet lite with per-tensor weights (Section 4.5, Table 10).
- Shows that quantization error is often biased, and gives the identity by which the expected output of a quantized linear layer is shifted by the weight error times the mean input, with a correction that can be absorbed into the bias (Section 3.3).

## Limits

- The accuracy results are measured on the paper's own pipelines and on the models it chose, chiefly ImageNet classifiers, and a smaller evaluation on segmentation, detection and GLUE; they are not a guarantee for another quantizer or another network.
- The paper states the schemes and the pipelines rather than proving a bound on the loss that quantization induces; its error discussion is the local rounding and clipping error and the empirical accuracy of the quantized models.
- The low-bit results depend on a calibration set and, for quantization-aware training, on the original training data and a hyperparameter search, which the paper says are the costs of that regime.
