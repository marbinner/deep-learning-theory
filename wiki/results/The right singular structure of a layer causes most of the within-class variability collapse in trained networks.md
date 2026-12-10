---
type: result
summary: "In MLP, VGG and ResNet networks trained by stochastic gradient descent with small initialization, the right singular structure of each layer's weights causes most of the per-layer drop of the within-class-to-between-class variability ratio."
rigor: empirical
provenance: published
source: "[[beaglehole2024average]]"
locator: "Section 6"
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
assumes: ["[[Small initialization of a deep network trained by stochastic gradient descent]]"]
unreported: ["data", "target", "objective"]
shows: ["[[Neural collapse]]"]
about: ["[[Average gradient outer product]]"]
review: draft
---

Decompose each fully connected layer as first applying the right singular structure of its weight matrix and then the composition of the non-linearity with the left singular vectors. The within-class-to-between-class variability ratio (the DNC1 metric) drops mostly at the first step: the right singular structure of the weights, and not the non-linearity, is responsible for directly inducing the majority of the within-class variability collapse. The measurement is of five-hidden-layer MLPs and ResNets trained on MNIST and CIFAR-10, and the source reports the same pattern for all combinations of datasets (MNIST, CIFAR-10, SVHN) and architectures (MLP, VGG, ResNet). The equiangular-tight-frame property of the class means (DNC2), in contrast, appears only in the final layer in this regime.

```quote
While both the non-linearity and $S_{l}V_{l}^{\top}$, and only these two components, can influence the DNC1 metric, we demonstrate that $S_{l}V_{l}^{\top}$ is responsible for directly inducing the majority of within-class variability collapse in neural networks trained by SGD with small initialization. [...] We see that the ratio of within-class to between-class variability decreases mostly between steps (1) and (2), due to the application of the right singular structure. Similar results are in Appendix E for all combinations of datasets (MNIST, CIFAR-10, SVHN) and architectures (MLP, VGG, and ResNet).
```

## Remarks

- The reading of the measurement goes through [[Neural feature ansatz]]: the [[Neural feature matrix|neural feature matrix]] of a layer is the squared right singular values times the right singular vectors' transpose, so if the neural feature matrix is correlated with the [[Average gradient outer product (definition)|average gradient outer product]], then the right singular structure projects into a similar space as the AGOP. The source notes that the trivial correlation between two independent uniform eigenvectors of dimension $512$ is at most about $0.04$, so the measured alignment is well above chance.
- The non-linearity does not directly reduce the ratio, but the source notes it is still crucial for expressivity: without it the network cannot interpolate the data or perform the feature learning that DNC needs at all.
- The regime is the one of [[Small initialization of a deep network trained by stochastic gradient descent]], in which the neural feature ansatz holds most consistently; the source notes that DNC2 was observed in related work in a regime of large initialization, and that in this small-initialization regime the low-rank bias prevents DNC2 outside the final layer.
- This is a measurement of one metric (the trace ratio) on three architectures and three datasets in one training regime; it is evidence for the AGOP mechanism of neural collapse in networks, not a proof of it.