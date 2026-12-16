---
type: assumption
summary: A ResNet18 classifier with cutout trained on a ten-class image dataset by stochastic gradient descent with Nesterov momentum 0.9 and a learning rate divided by five at epochs 60, 120 and 160.
axis: algorithm
source: "[[toneva2019empirical]]"
locator: "Section 3.1, Appendix 9"
review: draft
---

The network is an 18-layer residual network trained with cutout, data augmentation and the [[Cross-entropy loss|cross-entropy loss]], by [[Stochastic gradient descent with momentum|stochastic gradient descent]] with Nesterov momentum $0.9$, an initial learning rate of $0.1$ divided by five at epochs 60, 120 and 160. The source states no epoch count for this rule; the 200 epochs it gives for the CIFAR-10 runs are those of its Section 6 transfer experiment (line 189) and its Appendix 10 precision-recall experiment (lines 678, 680), and the underlying setup of [[devries2018improved]] trains for 200 epochs. The source uses the network on [[CIFAR-10]], reaching 3.99% test error, and on [[CIFAR-100]].

```quote
The ResNet18 is trained using cutout, data augmentation and stochastic gradient descent with a $0.9$ Nesterov momentum and a learning rate starting at 0.1 and divided by 5 at epochs $60$, $120$ and $160$.
```

## Remarks

- The condition is the training setup of the source's CIFAR-10 and CIFAR-100 runs, and of the WideResNet comparison only through the ordering it computes: the WideResNet-28-10 of Section 6 is trained with Adam at learning rate $0.001$ ([[Forgetting orderings transfer across architectures and epochs]]).
- The architecture is the ResNet18 of [[devries2018improved]], as implemented in that paper's cutout repository.
- The MNIST datasets are trained by a different rule, recorded in [[A two-convolutional-layer classifier trained by stochastic gradient descent with momentum and dropout]].
