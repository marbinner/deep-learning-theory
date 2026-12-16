---
type: result
summary: On CIFAR-10 and ImageNet, SVRG converges slightly faster than SGD on LeNet but is a little slower than SGD on ResNet on ImageNet and DenseNet on CIFAR-10, while SCSG performs worst in every comparison.
rigor: empirical
provenance: published
source: "[[defazio2019ineffectiveness]]"
locator: "Section 8, Figure 5"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]", "[[Stochastic variance reduced gradient]]", "[[Stochastic gradient descent with momentum]]", "[[Training recipe for the SVRG convergence comparison]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Variance reduction in deep learning]]"]
review: draft
---

The source compares the convergence rate of [[Stochastic gradient descent with momentum|SGD with momentum]], [[Stochastic variance reduced gradient|SVRG]] and the streaming method SCSG on [[CIFAR-10]] with LeNet, DenseNet and ResNet-110, and on [[ImageNet]] with ResNet-18, under the [[Training recipe for the SVRG convergence comparison|section's training recipe]]. On LeNet, SVRG converges slightly faster than SGD, whereas on the larger problems, including ResNet on ImageNet and DenseNet on CIFAR-10, SVRG is a little slower than SGD. The SCSG variant performs the worst in each comparison. The source reads this as consistent with the measured differences in variance reduction and with its hypothesis that SVRG performs worse for larger models.

```quote
On the LeNet
problem we see that SVRG converges slightly faster than SGD, whereas
on the larger problems including ResNet on ImageNet (Figure 5d)
and DenseNet on CIFAR10 they are a little slower than SGD . This is
consistent with the differences in the amount of variance reduction
observed in the two cases in Figure 2, and
our hypothesis that SVRG performs worse for larger models. The SCSG
variant performs the worst in each comparison.
```

## Method

The comparison plots test error against training progress in Figure 5; the CIFAR-10 curves are a moving average of ten runs with a standard-error band, while the ImageNet comparison uses a ResNet-18 architecture and a single run for each method (Section 8).

## Remarks

- The source states that the variance reduction of SVRG comes at the cost of heavy correlation between consecutive steps, so the reduction in variance does not have the direct impact on convergence rate that increasing the batch size or decreasing the learning rate has (Section 8).
- The source does not report the loss function or the initialization used in these runs.
