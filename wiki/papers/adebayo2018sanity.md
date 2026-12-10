---
type: paper
title: "Sanity Checks for Saliency Maps"
authors: [Julius Adebayo, Justin Gilmer, Michael Muelly, Ian J. Goodfellow, Moritz Hardt, Been Kim]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1810.03292"
doi: 10.48550/arXiv.1810.03292
summary: Proposes model-parameter and data randomization tests for saliency methods and finds that guided backpropagation and guided GradCAM are insensitive to higher-layer weights and to the labels.
review: draft
---

## What it shows

- A model parameter randomization test: reinitialize the weights of a trained network, in a cascading or an independent layer-by-layer fashion, and compare the explanation with the one for the trained network. A method that depends on what the model learned should change.
- A data randomization test: train the same architecture on a copy of the data with the labels permuted, and compare explanations. A method that depends on the input-label relationship should change.
- Guided BackProp and Guided GradCAM are invariant to the higher layers of Inception v3 on ImageNet: their maps stay similar to the trained model's until the lower layers are randomized, while gradients and GradCAM change as soon as the top layers are randomized.
- Visual inspection is misleading: gradient, gradient-times-input and integrated gradients keep a visually similar structure after several blocks are randomized, while the Spearman rank correlation without absolute values falls to zero.
- The authors analyze a one-layer sum-pooling convolutional network and show that its gradient map is determined by the local activation pattern, so the map resembles an edge detector; in a linear model the methods reduce to the weights or to gradient-times-input.
- The input dominates the product of the input and a noisy gradient, so methods that approximate gradient-times-input mostly return the input.

## Limits

- The experiments are on image models only: Inception v3 on ImageNet, a CNN and an MLP on MNIST and Fashion-MNIST, and an Inception v4 on skeletal radiograms for bone age. The paper does not test language or audio models.
- The tests are necessary conditions. A method that passes is not thereby faithful, and the paper says so: the tests rule out a method for tasks that depend on the model or the labels.
- Guided BackProp is not entirely invariant to the model: the paper's own correction notes that its maps change once the lower layers are randomized (footnote 4).
- The similarity measures are proxies: Spearman rank correlation, SSIM and a histogram-of-gradients correlation, which the authors calibrate against random masks but do not tie to a task.
