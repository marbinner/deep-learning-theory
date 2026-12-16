---
type: assumption
summary: A ResNet18 with cutout trained on a ten- or hundred-class image dataset, the architecture the source's CIFAR-10 and CIFAR-100 runs use.
axis: architecture
source: "[[toneva2019empirical]]"
locator: "Section 3.1, Appendix 9"
review: draft
---

The network is an 18-layer residual network trained with cutout, data augmentation and the [[Cross-entropy loss|cross-entropy loss]]. The source uses it on [[CIFAR-10]], reaching 3.99% test error, and on [[CIFAR-100]].

```quote
The ResNet18 architecture used for CIFAR-10 is described thoroughly in DeVries & Taylor (2017), its implementation can be found at https://github.com/uoguelph-mlrg/Cutout.
```

## Remarks

- The training rule — stochastic gradient descent with Nesterov momentum $0.9$ and a learning rate divided by five at epochs 60, 120 and 160 — is recorded in [[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]; this note names the function class, that one the optimizer.
- The WideResNet-28-10 of the transfer experiment is trained with Adam ([[Forgetting orderings transfer across architectures and epochs]]), so this note does not cover it.
- The MNIST datasets use the architecture of [[A convolutional classifier with two convolutional layers and one fully connected layer, on MNIST or permuted MNIST]].