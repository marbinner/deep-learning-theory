---
type: result
summary: Across the layers of AlexNet, VGG and ResNet networks, the intrinsic dimension of the representations first rises in the early layers, reaches a peak or a plateau, and then falls to low values in the final hidden layers.
rigor: empirical
provenance: published
source: "[[ansuini2019intrinsic]]"
locator: "Section 3.1, Figures 2 and 3"
assumes: ["[[ImageNet]]"]
unreported: [objective, algorithm]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Intrinsic dimension (definition)]]"]
about: ["[[Manifold hypothesis]]"]
review: draft
---

Across the layers of fourteen [[convolutional networks]] of the AlexNet, VGG and ResNet families, pretrained on [[ImageNet]], the [[intrinsic dimension (definition)]] of the representation follows a characteristic profile: it rises in the early layers, reaches a peak or a plateau, and then falls monotonically to low values in the final hidden layers. The authors call the profile hunchback-shaped. The profiles of the VGG and ResNet families approximately collapse onto one shape when plotted against relative depth, with peak values between 100 and 120 at a relative depth of 0.2 to 0.4.

```quote
In addition, we found that the variation of the ID along the hidden layers of CNNs follows a similar trend across different architectures – the early layers expand the dimensionality of the representations, followed by a monotonic decrease that brings the ID to reach low values in the final layers.
```

## Method

The intrinsic dimension is estimated with the TwoNN estimator (Section 2) at the pooling and fully connected layers of the fourteen networks, over the seven most populated ImageNet categories with 500 images each. The estimate for a category at a layer is the average over five random subsamples of 90 percent of the activations, and the value reported is the average over the seven categories (Appendix A.1.2 and A.1.3). The relative depth of a layer is its absolute depth divided by the number of layers of the network, batch normalization layers not counted.

## Remarks

- The finding is a profile across depth, not a statement about one layer; the peak is not at the same absolute depth in every network.
- The paper reports that the profile is not found in untrained networks, whose intrinsic dimension is largely flat across depth, nor in a network trained on randomly permuted labels, whose intrinsic dimension grows again in the second half of the network (Sections 3.3 and 3.5).
- The networks are pretrained on ImageNet and the paper does not report how they were trained, so the objective and the algorithm are not in the setup it reports.
- The authors explain the initial rise by low-level features that are irrelevant to the label but strongly correlated across images, and they support this with a modified MNIST dataset in which a luminance perturbation is added (Section 3.4).
