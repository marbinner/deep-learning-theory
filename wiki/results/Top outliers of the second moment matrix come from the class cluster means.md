---
type: result
summary: The top-C eigenvalues of the second moment matrix of the logit derivatives are approximated by the eigenvalues of the Gram matrix of the per-class cluster means, across data sets, architectures and sample sizes.
rigor: empirical
provenance: published
source: "[[papyan2019measurements]]"
locator: "Sections 4 and 5, Figures 6 and 7"
about: ["[[Hessian spectrum]]"]
assumes: ["[[Spectrum measured on the cross-entropy loss of a classifying network]]", "[[Spectrum estimated by Lanczos quadrature, not computed exactly]]"]
unreported: [data, target, initialization, algorithm]
architectures: ["[[Residual connections]]", "[[Convolutional networks]]"]
review: draft
---

For VGG11, ResNet18 and DenseNet40 trained on MNIST, Fashion MNIST and CIFAR10, and for VGG16 and ResNet50 on ImageNet, the columns of the matrix of logit derivatives fall into $C^2$ groups indexed by a class and a logit coordinate, which group into $C$ clusters indexed by a class. The variation of the columns inside a cluster is small next to the variation between clusters, and the top-$C$ eigenvalues of the second moment matrix $G$ of those columns are close to the eigenvalues of the $C\times C$ Gram matrix of the cluster means.

```quote
Our main finding in this work is that the top-$C$ outliers in the spectrum of $G$ can be approximated from the eigenvalues of the matrix $G_{1}=\Ave_{c}\{\delta_{c}\delta_{c}^{T}\}$. [...] We show that, empirically, the variation within each cluster is small compared to the variations between the clusters. That quantitative observation is responsible for the fact that the outliers in $G$ are attributable to the Gram of the cluster centers.
```

> [!notation]
> - $G$ — the second moment matrix of the logit derivatives: the term of the [[Generalized Gauss-Newton decomposition]] of the Hessian that carries its outliers.
> - $\delta$ — the derivative with respect to the parameters of one logit of one example; the subscripts of the source say the class of the example and the logit.

## Method

VGG11, ResNet18 and DenseNet40 are trained on MNIST, Fashion MNIST and CIFAR10 by stochastic gradient descent with momentum $0.9$, weight decay $5\times10^{-4}$ and batch size 128, for 200 epochs on the MNIST data and 350 on CIFAR10, at 20 sample sizes logarithmically spaced in $[10, 5000]$ and at the initial learning rate of 100 that gives the best test error: 18,000 experiments. VGG16 and ResNet50 are trained on ImageNet with a batch size of 512, an initial learning rate of 0.01 and 350 epochs, ResNet50 on 600 examples per class. The eigenvalues of the components are computed from the corresponding $C\times C$ Gram matrices, and the density of the whole matrix by Lanczos quadrature.

## Remarks

- The claim is empirical. The source proves that $G$ decomposes into a mean part and a covariance part and that the mean part splits into the three levels; what makes the Gram of the cluster centres give the outliers is the measured smallness of the within-cluster variation, and the paper reports deviations between the two without computing them.
- The clusters are found by averaging and not by a clustering algorithm: the group means of a class are averaged into a cluster centre, so the three levels are built into the decomposition and not discovered in it.
- Throughout stochastic gradient descent the group means first cluster by logit coordinate and only afterwards by the true class, which the paper places around epoch 18 for ResNet50 and epoch 10 for VGG16 on ImageNet. The structure above is therefore a late-training one.
- The decomposition assumes balanced classes; with unbalanced classes the leading term is a weighted sum with weights proportional to the number of examples in each class.
- [[papyan2018full]] reports the two bulks of $G$ that this decomposition leaves out, and attributes them to the covariance parts.