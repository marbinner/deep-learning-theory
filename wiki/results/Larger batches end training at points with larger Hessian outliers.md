---
type: result
summary: At the same learning rate and for the same number of iterations, a large-batch run ends at a point whose Hessian has larger positive eigenvalues than a small-batch run.
rigor: empirical
provenance: published
source: "[[sagun2017empirical]]"
locator: "Section 3.3 and Figure 4"
assumes: ["[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]"]
unreported: [data, target, initialization, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

A convnet of two convolution layers with ReLU and max-pooling followed by two fully connected layers is trained on 1,000 examples of MNIST with a mini-batch of 10 and with one of 512, at the learning rate at which both converge and for the same number of iterations. The exact Hessian at the end of the large-batch run has larger positive eigenvalues than the exact Hessian at the end of the small-batch one.

```quote
The large batch method locates points with larger positive eigenvalues.
```

## Method

The training set is 1,000 examples of MNIST. The same learning rate is used for both batch sizes, so that both algorithms take steps whose lengths are proportional to the norms of the corresponding averaged mini-batch gradients, and both are run to the same number of iterations. The exact Hessian is computed at the end of each run, through Hessian-vector products to machine precision, and the largest eigenvalues of the two are compared in Figure 4 of the source, which plots the outliers of each.

## Remarks

- The paper reads the comparison as bearing on the question whether large-batch and small-batch training land in different basins, and answers it elsewhere in the same paper: on CIFAR-10 with a bare AlexNet, a large-batch run followed by a small-batch one ends at a point that the straight line to the first joins with no barrier in the loss.
- The source reports one architecture, one data set and one learning rate. It does not report how the number of outliers varies with the batch size, only that the positive ones are larger.
- [[ghorbani2019investigation]] measures the ratio of the largest eigenvalue to the $K$-th throughout training and reports that a batch-normalized network keeps that ratio low; it does not vary the batch size.