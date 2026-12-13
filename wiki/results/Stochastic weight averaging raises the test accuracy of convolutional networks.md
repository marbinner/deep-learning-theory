---
type: result
summary: On CIFAR-10, CIFAR-100 and ImageNet, averaging the weights that stochastic gradient descent visits under a cyclical or constant learning rate raises the test accuracy of the convolutional networks tried over conventional training.
rigor: empirical
provenance: published
source: "[[izmailov2018averaging]]"
locator: "Section 4 and Tables 1 and 2"
assumes: ["[[Stochastic weight averaging (definition)]]", "[[Initialization from a conventionally trained model]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[ImageNet]]", "[[Cross-entropy loss]]"]
quantity: ["[[Classification error]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In the experiments of the source, [[Stochastic weight averaging (definition)|stochastic weight averaging]] reaches a lower test error than conventional training with [[Stochastic gradient descent (definition)|stochastic gradient descent]] on every convolutional network and dataset that it tries. The networks are VGG-16, a 164-layer preactivation ResNet and Wide ResNet-28-10 on both CIFAR datasets, PyramidNet-272 on [[CIFAR-100]] and [[Shake-Shake regularization|Shake-Shake]]-2x64d on [[CIFAR-10]], and ResNet-50, ResNet-152 and DenseNet-161 on [[ImageNet]]; the loss is the [[Cross-entropy loss|cross-entropy]] with an $\ell_2$ penalty. The networks start from a conventionally trained model, at the end of its schedule or at a part of it ([[Initialization from a conventionally trained model]]). The average raises test accuracy by about $0.5$ points on CIFAR-10, by $0.75$ to $1.5$ points on CIFAR-100 and by $0.6$ to $0.9$ points of top-1 accuracy over the pretrained models on ImageNet, over three runs; the CIFAR-10 figure excludes Shake-Shake, whose accuracy under conventional training the source says is already extremely high. On CIFAR-10 the averaged model outperforms the Fast Geometric Ensembling ensemble that the source compares with within one training budget, and on CIFAR-100 it usually needs more than one budget to match it; it is a single model rather than an ensemble.

```quote
Using SWA we achieve notable improvement in test accuracy over conventional SGD training on a range of state-of-the-art residual networks, PyramidNets, DenseNets, and Shake-Shake networks on CIFAR-$10$, CIFAR-$100$, and ImageNet. [...] For all models we report the mean and standard deviation of test accuracy over $3$ runs. In all conducted experiments SWA substantially outperforms SGD in one budget, and improves further, as we allow more training epochs. Across different architectures we see consistent improvement by $\approx 0.5\%$ on CIFAR-$10$ (excluding Shake-Shake, for which SGD performance is already extremely high) and by $0.75$-$1.5\%$ on CIFAR-$100$.
```

## Method

For VGG, Wide ResNet and Preactivation ResNet the source first trains with its conventional learning-rate schedule for about $75\%$ of the budget at which the network has converged, and for Shake-Shake and PyramidNet it uses a full budget (Section 4.1). It then continues with the schedule of Appendix A.1 --- a constant learning rate for VGG, Wide ResNet and Preactivation ResNet, a cyclical rate of cycle length $3$ iterations for PyramidNet and a cosine-based cycle of length $100$ epochs for Shake-Shake --- and records the weights at the minimum of each cycle, or at each epoch under a constant learning rate (Section 3.2). It averages those weights and recomputes the batch-normalization statistics in one pass over the data. The VGG, Preactivation ResNet and Wide ResNet experiments use $1$, $1.25$ and $1.5$ budgets; the Shake-Shake and PyramidNet experiments start from a full budget for their initialization and report the $1.25$ and $1.5$ budgets (Section 4.1 and Table 1); the ImageNet experiments continue from the pretrained models of the torchvision library for $10$ epochs and report the mean over three runs (Section 4.2).

## Remarks

- The comparison is between the averaged weights and the endpoint of conventional training at the same budget; the source also reports that the training loss of the averaged model is often slightly worse than that of the endpoint, so the gain is not a gain in fit.
- The source reports that an exponentially decaying running average of the weights under a decaying learning rate performs comparably to conventional training rather than better (Section 4). The gain it reports is for an equally weighted average taken under a cyclical or constant learning rate.
- The numbers are for the architectures and datasets listed, at the budgets in the source; the statement is not that every network improves.