---
type: paper
title: "Sanity Checks for Saliency Maps"
authors: [Julius Adebayo, Justin Gilmer, Michael Muelly, Ian Goodfellow, Moritz Hardt, Been Kim]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1810.03292"
summary: Proposes randomization tests for saliency methods and finds that some of them, Guided Backpropagation among them, produce maps that hardly change when the model's weights or the training labels are randomized.
review: draft
---

## What it shows

- Proposes two **sanity checks** for an explanation method: a model parameter randomization test, which compares the explanation of a trained network with that of a randomly initialized one, and a data randomization test, which compares it with that of a network trained on the same inputs with permuted labels.
- Randomizes the weights in two ways: cascading from the top layer down, and one layer at a time with the others fixed.
- Finds that the gradient, gradient-times-input and integrated gradients change when the weights are randomized, and that GradCAM changes when the layers downstream of the last convolutional layer are, while **Guided Backpropagation** and Guided GradCAM stay nearly unchanged until the layers closest to the input are randomized.
- Finds that visual inspection does not separate the two cases: gradient-times-input and integrated gradients still look like the input after several blocks are randomized, while the rank correlation without absolute values falls to zero.
- Explains the behaviour by the input dominating the map, together with earlier work which found that Guided Backpropagation seems to perform a partial recovery of the input, and by an analysis of a linear model and a one-layer convolutional network with sum pooling, in which the gradient depends on the local pattern of ReLU activations and so draws edges.
- Concludes that a method which does not change when the model or the labels are randomized cannot support tasks that depend on the model or on the input-label relationship, such as debugging or finding outliers.

## Limits

The experiments are on image classifiers: Inception v3 on ImageNet, and a CNN and an MLP on MNIST and Fashion-MNIST. The tests say whether a method is sensitive to the weights or the labels, not whether the explanation is right; a method can pass them and still mislead. The paper reports in a note that an earlier version said Guided Backpropagation was entirely invariant, and that the corrected experiments show it depends on the lower layers.
