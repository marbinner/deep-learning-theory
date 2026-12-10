---
type: result
summary: In AlexNet, VGG and ResNet networks pretrained on ImageNet, the intrinsic dimension of a hidden representation is orders of magnitude below the number of units in its layer.
rigor: empirical
provenance: published
source: "[[ansuini2019intrinsic]]"
locator: "Sections 3.1 and 3.3, Figure 3"
assumes: ["[[ImageNet]]"]
unreported: [objective, algorithm]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Intrinsic dimension (definition)]]"]
about: ["[[Manifold hypothesis]]"]
review: draft
---

For fourteen [[convolutional networks]] of the AlexNet, VGG and ResNet families, pretrained on [[ImageNet]], the [[intrinsic dimension (definition)]] of the representation in a layer is orders of magnitude smaller than the number of units in that layer. In the fourth pooling layer of a VGG-16 fine-tuned on a set of 1440 images of 40 rendered objects, the estimate is about 19 and the layer has about $10^5$ units. The estimate is not a linear one: the number of principal components needed for 90 percent of the variance of the last hidden layer of the same network is about 200, one or two orders of magnitude above its estimate of about 18.

```quote
Our analyses show that data representations in CNNs are embedded in manifolds of low dimensionality, which is typically several orders of magnitude lower than the dimensionality of the embedding space (the number of units in a layer).
```

## Method

The intrinsic dimension is estimated with the TwoNN estimator of [[ansuini2019intrinsic]] (Section 2), which uses the ratio of the distances to the second and first nearest neighbours of each point. For the fourteen networks, the representations are taken at pooling layers after a convolution or a block of convolutions, and at fully connected layers; the paper averages the estimates over the seven most populated ImageNet categories, using 500 images from each, and subsamples 90 percent of the activations five times per category. The values for the fine-tuned VGG-16 come from a separate dataset of 40 three-dimensional objects rendered in 36 views each, with 30 images per object for training and 6 for testing, and the estimate is the average over 20 random subsamples of 90 percent of the activations (Appendix A.1).

## Remarks

- The networks are pretrained on ImageNet; the paper downloads the fourteen models and does not report how they were trained, so the objective and the algorithm are not in the setup it reports.
- The TwoNN estimate is a lower bound for intrinsic dimension above about 20 on finite samples, so the numbers the paper reports above that value understate the intrinsic dimension (Section 2).
- The paper measures the intrinsic dimension of representations; it does not show that the low value is what makes the network generalize. It reports that the estimate of the last hidden layer correlates with test accuracy across architectures (Section 3.2).
