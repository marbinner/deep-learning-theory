---
type: result
summary: "LeNet on MNIST is linearly mode connected at initialization; standard ResNet-20, VGG-16, ResNet-50 and Inception-v3 are not: interpolating their minima from different SGD noise reaches random guessing."
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Section 3"
about: ["[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]", "[[Linear mode connectivity (definition)]]", "[[Stochastic gradient descent with momentum]]"]
models: []
architectures: ["[[Convolutional networks]]"]
assumes: ["[[Stochastic gradient descent with momentum]]", "[[Adam]]"]
unreported: [data, target]
review: draft
---

[[frankle2020linear]] perform instability analysis at initialization on the networks of their Table 1: train two copies of the same randomly initialized network with different samples of SGD noise (different data orders and augmentations), then measure the [[Error barrier|error barrier]] along the straight line segment between the two trained copies, averaged over three initializations and three data orders each.

- LeNet (MNIST, Adam) is the exception: its error rises slightly when interpolating, by less than one percentage point.
- For standard ResNet-20 and VGG-16 on CIFAR-10, and ResNet-50 and Inception-v3 on ImageNet, trained with [[Stochastic gradient descent with momentum|SGD with momentum]], both the training and the test error rise to the point of random guessing along the segment between the minima of the two copies.

The paper concludes that, in general, larger-scale image classification networks are unstable at initialization according to linear interpolation.

```quote
Except for LeNet (MNIST), none of the networks are stable at initialization. In fact, train and test error rise to the point of random guessing when linearly interpolating. LeNet’s error rises slightly, but by less than a percentage point. We conclude that, in general, larger-scale image classification networks are unstable at initialization according to linear interpolation.
```

## Method

Two copies of the network are trained from the same random initialization to completion with different data orders and augmentations, the interpolation is evaluated at 30 evenly spaced values of the mixing parameter, and the barrier is averaged over three initializations and three data orders (nine combinations). The networks, their hyper-parameters and the sparsity levels are those of the source's Table 1.

## Remarks

- The result is empirical: the paper reports the barrier measured on these networks, not a proof that the barrier is positive for every initialization.
- The source reports train instability as well; for ResNet-50 and Inception-v3 the train barrier is slightly higher than the test barrier at all points, so train stability occurs later for ResNet-50 and does not occur within the range analysed for Inception-v3.
- The data sets are MNIST, CIFAR-10 and ImageNet; the paper does not give the barrier for other data sets, so the parts `data` and `target` of the setup are left unreported. The networks are randomly initialized (Algorithm 1 of the source) and the optimizer is given per network in Table 1: the note assumes [[Stochastic gradient descent with momentum]] for ResNet-20, VGG-16, ResNet-50 and Inception-v3, and [[Adam]] for LeNet; the training loss is not named in the paper, so `objective` is left unreported.
