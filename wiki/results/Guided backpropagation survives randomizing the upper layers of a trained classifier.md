---
type: result
summary: Guided backpropagation produces nearly the same saliency map for a trained image classifier and for one whose upper layers have been randomly re-initialized.
rigor: empirical
provenance: published
source: "[[adebayo2018sanity]]"
locator: "Section 3.1, Figure 4"
assumes: ["[[ImageNet]]", "[[Cross-entropy loss]]"]
unreported: [initialization, algorithm]
architectures: ["[[Convolutional networks]]"]
shows: ["[[Interpretability illusions]]"]
review: draft
---

Randomize the weights of a trained image classifier, either from the top down or one layer at a time, and compute the saliency map of the same input before and after each randomization. For the gradient the map changes as soon as the layers above are randomized, GradCAM's changes when the layers downstream of the last convolutional layer are, and for gradient-times-input and integrated gradients the rank correlation without absolute values falls to near zero, although those maps still look like the input. For guided backpropagation and guided GradCAM the map stays both visually and quantitatively similar to the map of the trained network until the layers closest to the input are randomized. A map that does not change when the weights that compute the prediction are replaced by random numbers cannot be an explanation of what those weights compute, so the method's output looks like a mechanism without being one. Under the data randomization test, where the model is trained on the same inputs with permuted labels, the paper reports that guided backpropagation's masks change visually and still highlight parts of the input that look plausible.

```quote
However, Guided Backprop (along with Guided GradCAM) is invariant to higher layer weights. Masks derived from Guided Backprop remain visually and quantitatively similar to masks of a trained model until lower layer weights (those closest to the input) are randomized.
```

## Method

The trained model is Inception v3 on ImageNet; the paper repeats the test on a convolutional network on Fashion-MNIST and a multilayer perceptron on MNIST. Weights are randomized in two ways: in cascading order, where the layers from the logits down to some block are re-initialized and the rest are kept, and independently, where one layer or block at a time is re-initialized with the others fixed. Similarity between the original and the randomized map is measured by the Spearman rank correlation with and without absolute values, the structural similarity index, and the Pearson correlation of histograms of oriented gradients. In the data randomization test the same architecture is trained on the same inputs with the labels permuted until it fits the training set, and the maps of the two models are compared in the same way.

## Remarks

The paper corrects an earlier version: guided backpropagation is not invariant to all layers, only to the higher ones, and its maps still change once the lowest layers are randomized. The test measures sensitivity to the weights and the labels, not correctness: a method can pass it and still give a misleading explanation. The paper explains the behaviour by the input dominating the map, and notes earlier work which found that guided backpropagation seems to perform a partial recovery of the input (Section 2.1); it supports the explanation with a linear model and a one-layer sum-pooling convolutional network, whose gradient depends on the local pattern of activations and so draws edges.
