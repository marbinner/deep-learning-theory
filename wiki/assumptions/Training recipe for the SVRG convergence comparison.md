---
type: assumption
summary: In the convergence comparison, the CIFAR-10 runs train SGD, SVRG and SCSG with momentum 0.9 and learning rate 0.1 reduced tenfold at epochs 150 and 225, and the ImageNet comparison uses ResNet-18 and one run of each method.
axis: algorithm
source: "[[defazio2019ineffectiveness]]"
locator: "Section 8"
review: draft
---

For the CIFAR-10 comparison, the convergence-rate comparison of [[defazio2019ineffectiveness]] trains [[Stochastic gradient descent with momentum|SGD with momentum]], [[Stochastic variance reduced gradient|SVRG]] and the streaming method SCSG with the same momentum $0.9$ and learning rate $0.1$, reduced tenfold at epochs 150 and 225, and their curves average ten runs; the ImageNet comparison uses a ResNet-18 architecture and a single run of each method, and the source does not state its momentum, learning rate or decay epochs.

```quote
For our CIFAR10 experiment,
an average of 10 runs is shown for each method, using the same momentum
(0.9) and learning rate (0.1) parameters for each, with a 10-fold
reduction in learning rate at epochs 150 and 225. We were not able
to see any improvement from using alternative hyper-parameters for
each method. A comparison was also performed on ImageNet using a ResNet-18
architecture and a single run for each method. Run-to-run variability
is much lower for image-net.
```

## Remarks

- The source reports that it was not able to see any improvement from using alternative hyperparameters for each method (Section 8).
