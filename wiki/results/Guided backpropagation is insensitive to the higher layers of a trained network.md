---
type: result
summary: Randomly reinitializing the higher layers of a trained Inception v3 leaves its guided backpropagation maps close to the trained model's, while gradient and GradCAM maps change at once.
rigor: empirical
provenance: published
source: "[[adebayo2018sanity]]"
locator: "Section 3.1, Figure 2"
assumes: ["[[ImageNet]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
about: ["[[Attribution methods]]"]
review: draft
---

Reinitialize the weights of a trained Inception v3 network on [[ImageNet]] block by block, from the output layer towards the input, and compare the guided backpropagation maps with those of the trained network. The maps remain visually and quantitatively similar, and the Spearman rank correlation with absolute values stays high, until the blocks closest to the input are reinitialized. The gradient and GradCAM maps, by contrast, change as soon as the top blocks are reinitialized.

```quote
The gradient shows sensitivity while Guided Backprop is invariant to higher layer weights. We find that the gradient map is, indeed, sensitive to model parameter randomization. Similarly, GradCAM is sensitive to model weights if the randomization is downstream of the last convolutional layer. However, Guided Backprop (along with Guided GradCAM) is invariant to higher layer weights. Masks derived from Guided Backprop remain visually and quantitatively similar to masks of a trained model until lower layer weights (those closest to the input) are randomized.
```

## Method

The authors take an Inception v3 model pretrained on ImageNet and reinitialize, in turn, the weights, biases and batch-normalization variables of each of its 17 blocks, starting from the block nearest the output and proceeding towards the input. At each step they compute the guided backpropagation map for an input image and compare it with the map of the unmodified model, by visual inspection and by the Spearman rank correlation with and without absolute values, SSIM and a histogram-of-gradients correlation. The guided backpropagation map stays close to the original until the lower blocks are reinitialized; the gradient and GradCAM maps change as soon as the top block is.

## Remarks

- The authors report that Guided BackProp is not entirely invariant: it changes when the lower layers, those closest to the input, are reinitialized (footnote 4 of the source).
- The same paper reports an independent layer-by-layer randomization with the same conclusion, and a data randomization test in which Guided BackProp maps remain plausible after the labels are permuted.
- The statement is about one architecture, one dataset and one family of maps. It does not say that guided backpropagation is independent of every parameter.
