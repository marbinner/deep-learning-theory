---
type: assumption
summary: A classifying network trained by stochastic gradient descent with momentum, with the batch size, momentum and number of epochs the source states.
axis: algorithm
source: "[[papyan2018full]]"
locator: "Appendix C.1"
review: draft
---

The network is trained by [[Stochastic gradient descent with momentum|stochastic gradient descent]] with momentum on a fixed data set of images, for a number of epochs and at a batch size the source states.

```quote
We use stochastic gradient descent with $0.9$ momentum, $5{\times}10^{-4}$ weight decay and $128$ batch size. We train for $200$ epochs in the case of MNIST and FashionMNIST and $350$ in the case of CIFAR10 and CIFAR100, annealing the initial learning rate by a factor of $10$ at $1/3$ and $2/3$ of the number of epochs.
```

## Remarks

- In the sources on this subject the initial learning rate is chosen by a sweep over a hundred logarithmically spaced values, the one that gives the best test error at the last epoch ([[papyan2018full]], Appendix C.1; [[papyan2019measurements]], Section 5). A statement that varies the learning rate on purpose, as [[Lowering the learning rate contracts the large Hessian eigenvalues]] does, is not covered by the setting of the sweep.
- The condition says nothing about the architecture. Whether the network has batch normalization or residual connections is a further condition, and [[Batch normalisation keeps the Hessian free of large outliers]] is about what one of them does to the spectrum.
- Both sources train without input randomization and with dropout replaced by batch normalization, because the methods that estimate the spectrum assume a deterministic linear operator ([[papyan2018full]], Appendix C.3; [[papyan2019measurements]], Section 5.1).