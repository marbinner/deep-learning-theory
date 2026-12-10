---
type: result
summary: The spectrum of the Hessian of a trained classifying network is a dense bulk of eigenvalues near zero with a handful of outliers far from it, and the number of outliers is of the order of the number of classes.
rigor: empirical
provenance: published
source: "[[papyan2018full]]"
locator: "Sections 4 and 6, Figures 2 and 5"
shows: ["[[Hessian spectrum]]"]
assumes: ["[[Spectrum measured on the cross-entropy loss of a classifying network]]", "[[Hessian measured at an iterate on the full-batch loss]]", "[[A classifying network trained by stochastic gradient descent with momentum]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]", "[[Spectrum estimated by Lanczos quadrature, not computed exactly]]"]
unreported: [data, target, initialization]
architectures: ["[[Convolutional networks]]"]
review: draft
---

For VGG11, an architecture with 28 million parameters, trained by [[Stochastic gradient descent with momentum|stochastic gradient descent]] on MNIST, FashionMNIST, CIFAR10 and CIFAR100, the spectrum of the Hessian of the training loss is a dense bulk of eigenvalues concentrated near zero together with a small number of eigenvalues isolated from it, and the number of outliers is arguably equal to the number of classes. The same structure appears in the Hessian of the test loss, at a different magnitude.

The bulk holds almost all of the eigenvalues: the number of parameters, 28 million, is large next to the number of training examples, at most 50 thousand per class, and the spectrum has a big concentration of eigenvalues at zero because of it. The outliers are located by a rank-$C$ deflation by subspace iteration followed by Lanczos quadrature of the deflated operator, which places them precisely and sharpens the resolution of the bulk.

```quote
We confirm previous reports of bulk-and-outliers structure, this time at the full scale of modern state-of-the-art nets and on real natural images. We find that the bulk-and-outliers structure indeed manifests itself across many different datasets, networks and control parameters. As a teaser for what is to come, Figure 2 shows the train and test Hessian of VGG11 – an architecture with 28 millions of parameters – on various known datasets.
```

## Method

The networks are VGG11 and ResNet18 trained on MNIST, FashionMNIST, CIFAR10 and CIFAR100 by stochastic gradient descent with momentum $0.9$, weight decay $5\times10^{-4}$ and batch size 128, for 200 epochs on MNIST and FashionMNIST and 350 on the CIFAR data, with the initial learning rate annealed by a factor of ten at one third and two thirds of the epochs. For each data set and network the initial learning rate is chosen from 100 logarithmically spaced values in $[0.25, 10^{-4}]$, the one with the best test error at the last epoch, and each is run at 20 training sample sizes logarithmically spaced in $[10, 5000]$: 16,000 experiments in all. Networks are trained without input randomization, with dropout replaced by batch normalization, because the methods assume a deterministic linear operator.

The spectra are approximations. Each operator is first normalized, then its density is estimated by Lanczos quadrature with a number of iterations of the order of a hundred, one starting vector and a fixed number of points on the axis, and the result is denormalized. The top-$C$ eigenvalues are located by subspace iteration run for a comparable number of iterations, and the quadrature is then run on the rank-$C$ deflated operator. Networks are not trained without batch normalization anywhere in the paper.

## Remarks

- The count of outliers is the paper's own hedge: Figure 2 says "arguably the number of outliers is equal to the number of classes", and the deflation step assumes how many there are, $C$.
- [[sagun2016eigenvalues]] and [[sagun2017empirical]] report the same two-part structure on networks of a few thousand parameters and call the scattered eigenvalues edges; [[papyan2019measurements]] reports it as previous work at this scale. This note states the observation at the scale of [[papyan2018full]] and not the earlier ones.
- The magnitude of the train Hessian and of the test Hessian differ clearly, although both are normalized by the number of terms that contribute to them ([[papyan2018full]], Figure 2). The observation above is about the training Hessian, and says nothing about the test one beyond that its structure is the same.
- The paper reports that the second term of the [[Generalized Gauss-Newton decomposition]] is never negligible next to the first, against the assumption that would let the Hessian be replaced by that first term ([[papyan2018full]], Section 4).