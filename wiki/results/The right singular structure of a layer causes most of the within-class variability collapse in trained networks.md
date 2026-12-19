---
type: result
summary: "In MLP, VGG and ResNet networks trained by stochastic gradient descent with small initialization, the right singular structure of each layer's weights causes most of the per-layer drop of the within-class-to-between-class variability ratio."
rigor: empirical
provenance: published
source: "[[beaglehole2024average]]"
locator: "Section 6"
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
assumes: ["[[Small initialization of a deep network trained by stochastic gradient descent]]", "[[MNIST]]", "[[CIFAR-10]]", "[[SVHN]]"]
shows: ["[[Neural collapse]]"]
about: ["[[Average gradient outer product]]", "[[Neural collapse under end-to-end training]]"]
review: draft
---

Decompose each fully connected layer as first applying the right singular structure of its weight matrix and then the composition of the non-linearity with the left singular vectors. The within-class-to-between-class variability ratio (the DNC1 metric) drops mostly at the step of the layer that applies the right singular structure, before the step that applies the non-linearity: the right singular structure of the weights, and not the non-linearity, is responsible for directly inducing the majority of the within-class variability collapse. The measurement is of five-hidden-layer MLPs, ResNets and VGGs trained on MNIST, CIFAR-10 and SVHN; the source reports the same pattern for each architecture on each dataset (Appendix E, Figures 7 to 9). The equiangular-tight-frame property of the class means (DNC2), in contrast, appears only in the final layer in this regime.

```quote
While both the non-linearity and $S_{l}V_{l}^{\top}$, and only these two components, can influence the DNC1 metric, we demonstrate that $S_{l}V_{l}^{\top}$ is responsible for directly inducing the majority of within-class variability collapse in neural networks trained by SGD with small initialization. [...] We see that the ratio of within-class to between-class variability decreases mostly between steps (1) and (2), due to the application of the right singular structure. Similar results are in Appendix E for all combinations of datasets (MNIST, CIFAR-10, SVHN) and architectures (MLP, VGG, and ResNet).
```

## Remarks

- The reading of the measurement goes through [[Neural feature ansatz]]: the [[Neural feature matrix|neural feature matrix]] of a layer is the squared right singular values times the right singular vectors' transpose, so if the neural feature matrix is correlated with the [[Average gradient outer product (definition)|average gradient outer product]], then the right singular structure projects into a similar space as the AGOP. The source notes that the trivial correlation between two independent uniform eigenvectors of dimension $512$ is at most about $0.04$, so the measured alignment is well above chance.
- The non-linearity does not directly reduce the ratio, but the source notes it is still crucial for expressivity: without it the network cannot interpolate the data or perform the feature learning that DNC needs at all.
- The regime is the one of [[Small initialization of a deep network trained by stochastic gradient descent]], in which the neural feature ansatz holds most consistently; the source notes that DNC2 was observed in related work in a regime of large initialization, and that in this small-initialization regime the low-rank bias prevents DNC2 outside the final layer.
- This is a measurement of one metric (the DNC1 metric, the ratio of the trace of the within-class covariance to the trace of the between-class covariance) on three architectures and three datasets in one training regime; it is evidence for the AGOP mechanism of neural collapse in networks, not a proof of it.
- The objective the source reports for these runs is the mean squared error, with the per-architecture SGD schedules of Appendix D: VGG for 600 epochs with momentum 0.9 and learning rate 0.01, ResNet for 300 epochs with no momentum and learning rate 0.05, MLPs for 500 epochs with no momentum and learning rate 0.05. The three architectures did not share one optimizer configuration: VGG and MLPs used an initialization scale of 0.3 in the intermediate layers (0.2 for MNIST), ResNet used 0.2 in every dataset.
- On [[Neural collapse under end-to-end training]]: In MLPs, VGGs and ResNets trained end-to-end by stochastic gradient descent with small initialization, the within-class-to-between-class variability ratio of each layer drops mostly at the step that applies the right singular structure of the layer's weights rather than the step that applies the non-linearity. The source finds the right singular structure responsible for directly inducing the majority of the within-class variability collapse, while the non-linearity does not directly reduce the metric but is crucial for expressivity, without which the network could not interpolate the data or learn features at all. The measurement is empirical and within one regime, and it speaks to which component of a trained layer induces the drop of the first property, not to which training procedures drive the collapse.