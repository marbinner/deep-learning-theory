---
type: paper
title: "A Benchmark for Interpretability Methods in Deep Neural Networks"
authors: [Sara Hooker, Dumitru Erhan, Pieter-Jan Kindermans, Been Kim]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1806.10758"
summary: Proposes remove-and-retrain as a measure of feature-importance accuracy and finds that gradients, integrated gradients and guided backpropagation rank no better than random on three image datasets.
review: draft
---

## What it shows

- ROAR, Remove And Retrain: rank the input features by an importance estimate, replace the top fraction with a constant, retrain the model from random initialization on the modified data, and measure the test accuracy. A more accurate estimate removes information that hurts the retrained model more.
- Retraining is what separates the effect of removing information from the effect of shifting the distribution: without it, a random ranking appears to destroy a model that was never retrained.
- On ImageNet, Birdsnap and Food 101 with ResNet-50, the base estimators — gradients, integrated gradients and guided backpropagation — perform on par with or worse than a random ranking of features, and on par with or worse than a Sobel edge filter, at every fraction of features removed.
- Classic SmoothGrad does not improve on a single estimate and is sometimes worse; SmoothGrad-Squared and VarGrad, which average squared or variance of noisy estimates, far outperform both the base methods and the random ranking.
- A model trained on 10% of the pixels chosen at random still reaches 63.53% top-1 accuracy on ImageNet against 76.68% on the unmodified data, so much of the input is redundant for the task.

## Limits

- The benchmark is run on image classification with ResNet-50 only, on three datasets; the paper does not claim that its ranking of methods transfers to other architectures or modalities.
- ROAR retrains a model on the modified data, so the model that is evaluated is not the model whose importance estimates were ranked; the paper discusses when this matters, and notes that ROAR may show no degradation until a complete set of redundant features is removed.
- The measure is of approximate accuracy, not of faithfulness to the original computation.
- The paper's positive result is about ensemble variants, and the authors say that why they work is not understood.
