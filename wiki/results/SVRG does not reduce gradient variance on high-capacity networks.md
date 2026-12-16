---
type: result
summary: On CIFAR-10, SVRG reduces the variance of the gradient estimate relative to SGD on LeNet-5 but increases it for most of each epoch on ResNet-110 and DenseNet-40-36, with a scaled-down ResNet-18 in between.
rigor: empirical
provenance: published
source: "[[defazio2019ineffectiveness]]"
locator: "Section 3, Figure 2"
assumes: ["[[CIFAR-10]]", "[[Stochastic variance reduced gradient]]", "[[Training recipe for the SVRG gradient variance measurement]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Gradient variance ratio of SVRG to SGD]]"]
about: ["[[Variance reduction in deep learning]]"]
review: draft
---

The source measures the [[Gradient variance ratio of SVRG to SGD|gradient variance ratio of SVRG to SGD]] during training on [[CIFAR-10]] with four models of increasing capacity: LeNet-5 (about 62 thousand parameters), a ResNet-18 scaled down to about 69 thousand parameters, a ResNet-110 with 1.7 million parameters and a DenseNet-40-36 with about 1.5 million parameters. Under the [[Training recipe for the SVRG gradient variance measurement|section's training recipe]], the ratio behaves differently by model:

- for LeNet-5, the SVRG step has consistently lower variance than SGD, by a factor between 4 and 2 depending on the position within the epoch, during the initial phase of convergence;
- for ResNet-110 and DenseNet-40-36, the ratio shows an increase in variance for the majority of each epoch up to the first step-size reduction at epoch 150; even at 2% progress through each epoch the variance reduction is only a factor of 2;
- the small ResNet sits between these two extremes, showing some variance reduction mid-epoch at the early stages of optimization, less than the LeNet model of similar size.

```quote
Figure 2 shows how this variance ratio depends
dramatically on the model used. For the LeNet model, the SVRG step
has consistently lower variance, from 4x to 2x depending on the position
within the epoch, during the initial phase of convergence.

[...]

SVRG fails to show a variance reduction for the majority of each epoch
when applied to modern high-capacity networks, whereas some variance
reduction is seem for smaller networks.

In contrast, the results for the DenseNet-40-36 model as well as the
ResNet-110 model show an increase in variance, for the majority
of each epoch, up until the first step size reduction at epoch 150.
Indeed, even at only 2% progress through each epoch, the variance
reduction is only a factor of 2, so computing the snapshot pass more
often than once an epoch can not help during the initial phase of
optimization.

The small ResNet model sits between these two extremes, showing some
variance reduction mid-epoch at the early stages of optimization.
Compared to the LeNet model of similar size, the modern architecture
with its greater ability to fit the data also benefits less from the
use of SVRG.
```

## Method

The variance of the SVRG gradient estimate and of the SGD stochastic gradient was estimated with a pass over the full dataset at multiple points within each epoch; the source notes that some noise remains from data augmentation, and that transform-locking and batch-norm-reset techniques were used in order to get the most favourable performance out of SVRG (Section 3).

## Remarks

- The source's statement that SVRG is effective for a ratio below $1/3$ is part of the definition of the ratio.
- The source names the model that sits between the two extremes the small ResNet, the scaled-down ResNet-18 of about 69 thousand parameters. It does not report the loss function or the initialization used in these runs.
