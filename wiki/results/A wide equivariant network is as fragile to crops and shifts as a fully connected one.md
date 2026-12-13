---
type: result
summary: On CIFAR-10, a wide translation-equivariant convolutional network degrades under crops and translations of the test images as fast as a fully connected network; a narrow equivariant network with weight decay falls off much slower.
rigor: empirical
provenance: published
source: "[[lee2020finite]]"
locator: "Section 3.11, Figure 10"
assumes: ["[[CIFAR-10]]", "[[Squared loss]]"]
unreported: [architecture, regime]
supports: ["[[Equivariance may explain why a finite convolutional network beats its infinite-channel limit]]"]
models: []
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

A test in which a network that can exploit translation equivariance should show it: if a convolutional network exploits equivariance, its accuracy should fall off more slowly than that of a fully connected network when the test images are cropped or shifted. On CIFAR-10, a wide translation-equivariant convolutional network with a vectorized readout (the source's CNN-VEC, 512 channels, NTK parameterization, critical initialization) degrades with the magnitude of the perturbation as fast as a fully connected network of 2048 units, which the authors read as equivariance not being exploited. A narrow equivariant network of 128 channels with weight decay falls off much more slowly, and the translation-invariant convolutional network with global average pooling (CNN-GAP) is, as expected, the most robust. Each point is the average accuracy over 20 random seeds.

```quote
Figure 10: Equivariance is only leveraged in a CNN model outside of the kernel regime. If a CNN model is able to utilize equivariance effectively, we expect it to be more robust to crops and translations than an FCN. Surprisingly, performance of a wide CNN-VEC degrades with the magnitude of the input perturbation as fast as that of an FCN, indicating that equivariance is not exploited. In contrast, performance of a narrow model with weight decay (CNN-VEC+L2+narrow) falls off much slower. Translation-invariant CNN-GAP remains, as expected, the most robust.
```

## Method

The networks are trained on CIFAR-10 with the mean squared error loss by mini-batch SGD at a constant learning rate equal to the critical learning rate (the source's learning rate factor set to 1), and the accuracy is averaged over 20 random seeds. The wide CNN-VEC has 512 channels, the narrow one 128 channels with an L2 regularization strength of 10^-7, the FCN 2048 hidden units, all with the NTK parameterization and critical initialization. Each test image is cropped or translated, and the accuracy is plotted against the magnitude of the perturbation; the crop transformation uses zero-padding and the translation uses circular boundary conditions after shifting the images, and the shift direction is chosen at random.

## Remarks

- The source frames the result with a conjecture of its own, in the words of its Section 3.11 heading: equivariance "is only beneficial for narrow networks far from the kernel regime", and the authors "conjecture that equivariance can only be leveraged far from the kernel regime". The fragility test is their controlled confirmation of that conjecture, not a proof of it.
- The finding bears on [[Equivariance may explain why a finite convolutional network beats its infinite-channel limit]] on the side of the networks, and the bearing is the wiki's, not the source's: the source does not compare this test with the gap of any other paper, and it does not say what the gap of a wide equivariant network would be. What the source says is that the wide equivariant network degrades "as fast as that of an FCN, indicating that equivariance is not exploited", and, elsewhere in the same paper, that "infinite FCN and CNN-VEC outperform their respective finite networks" (§3.1, Figure 1). What the source measures is one controlled experiment on one dataset; it does not identify the mechanism of any accuracy gap, and its conjecture about the kernel regime is its own.
- The source's symbols are `CNN-VEC` for the convolutional network with a vectorized readout, `CNN-VEC+L2+narrow` for the narrow variant with weight decay, `CNN-GAP` for the one with global average pooling and `FCN` for the fully connected network; this wiki quotes them as code.
- The parts of the setup the source reports and the Method above states — the mean squared error loss, named in `assumes` as the [[Squared loss]], the mini-batch SGD at the critical learning rate, and the critical initialization, with the source's weight variance of 2 and bias variance of 0.01 (Appendix C) — are given there in the source's own terms, because the wiki holds no condition note for the learning rate, the initialization or the optimizer. The channel counts, the weight decay strength and the number of seeds belong to the experiment and not to a condition. What is left under `unreported` is the architecture beyond the four families the source names, and the regime: the source reports neither as a condition.
