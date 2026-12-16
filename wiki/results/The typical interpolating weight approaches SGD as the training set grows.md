---
type: result
summary: On binary-weight convolutional networks, the typical test accuracy of random interpolating weights approaches that of gradient descent as the training set grows.
rigor: empirical
provenance: published
source: "[[pakman2026revisiting]]"
locator: "Section 5, Table 2, and Section 6"
assumes: ["[[MNIST]]", "[[Fashion-MNIST]]", "[[Balanced class sizes]]", "[[Binary weights]]", "[[Uniform prior over binary weights]]", "[[Random sampling of interpolating weights]]", "[[Training binary networks with Binary Connect and Adam]]"]
unreported: ["objective"]
about: ["[[SGD as a Bayesian sampler]]"]
quantity: ["[[Classification error]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

For binary-weight convolutional networks on [[MNIST]] and [[Fashion-MNIST]], with balanced training sets of 30, 300 or 600 examples, the typical [[Classification error|classification error]] of a weight drawn uniformly from those that achieve zero training error is higher than that of a weight found by gradient descent or stochastic gradient descent, and the advantage of gradient training in generalization accuracy generally diminishes as the training set size grows. At the smallest training set sizes, stochastic gradient descent reaches atypical regions of parameter space whose classification error is substantially lower than that of typical random interpolating solutions; as the training set grows, the typical interpolating solution approaches the performance of stochastic gradient descent.

```quote
By explicitly probing intermediate training set sizes, we show that the relationship between random sampling and gradient-based training is strongly data-dependent. When training data are scarce, interpolating solutions are abundant but highly heterogeneous in test performance. In this regime, SGD consistently reaches atypical regions of parameter space that generalize substantially better than typical random interpolating solutions. As the dataset grows, however, the density of interpolating states becomes increasingly concentrated around a narrow range of test accuracies. In this regime, the typical interpolating solution approaches the performance achieved by SGD, and the apparent advantage of optimization diminishes.
```

## Method

The density of states over training accuracy and test accuracy is estimated with the Replica Exchange Wang–Landau algorithm on binary-weight networks with uniform prior over all binary weight configurations. Three architectures are studied: a base convolutional network with one convolutional layer, max-pooling and two fully connected layers, a deeper network with an additional convolutional layer, and a wider network with a wider first fully connected layer (Table 1). Training sets are balanced over the ten classes with sizes 30, 300 and 600, and the test sets have $10,000$ examples. The typical random interpolating solution is the test accuracy at which the density of interpolating states is largest. Gradient descent and stochastic gradient descent are trained with Binary Connect and [[Adam]] at learning rate $10^{-4}$; stochastic gradient descent uses mini-batches of size 5, 30 and 60 for training set sizes 30, 300 and 600 respectively, and both are compared with that typical accuracy in Table 2.

## Remarks

- The statement is about the Bayesian posterior over weights induced by a uniform binary prior conditioned on zero training error, not the Bayesian posterior over functions, and it compares the typical test accuracy (the mode of the volume density) rather than the probability of individual functions at each error.
- The source frames this as a data-size-dependent transition in the volume hypothesis: when training data are scarce SGD reaches atypical regions that generalize better than typical random interpolating solutions, while as the dataset grows the density of interpolating states concentrates around a narrow range of test accuracies and the typical interpolating solution approaches SGD; optimization-induced bias is essential in small-data regimes and architectural bias increasingly shapes the geometry of solution space as more data are observed (Section 6).
- The source does not report the loss used to train the networks, so the objective part of the setup is left unreported. The training set sizes are those of the experiments and are not a condition on the regime.
- The source focuses on binary-weight networks and moderate-scale architectures, which differ from continuous-weight models, and restricts the estimated test accuracy range to a 10% window around the maximum density (Section 6 and Section 4).
