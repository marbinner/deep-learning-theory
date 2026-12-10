---
type: result
summary: On CIFAR-10, increasing the batch size in place of decaying the learning rate reproduces the training and test curves of the decay schedule, and on ImageNet its test curve, with far fewer parameter updates.
rigor: empirical
provenance: published
source: "[[smith2018decay]]"
locator: "Section 5.1 to Section 5.4, Figures 2 to 6"
shows: ["[[Linear scaling of the learning rate with the batch size]]"]
uses: ["[[Noise scale of the SGD trajectory]]"]
assumes: ["[[The batch is much smaller than the training set]]", "[[CIFAR-10]]", "[[ImageNet]]", "[[Stochastic gradient descent (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[Cross-entropy loss]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
review: draft
---

On [[CIFAR-10]] with a 16-4 wide ResNet, and on [[ImageNet]] with Inception-ResNet-V2, the source compares two schedules that reduce the [[Noise scale of the SGD trajectory|noise scale]] by the same factors: one holds the batch size fixed and decays the learning rate by a factor of five or ten at each step, the other holds the learning rate fixed and increases the batch size by the same factor at every step on CIFAR-10, while on ImageNet it increases the batch size once, to 81920, and then decays the learning rate at the following two steps. On CIFAR-10, the training and test curves of the two schedules nearly coincide as functions of the number of epochs for [[Stochastic gradient descent with momentum|SGD with momentum]], and the test curves do for [[Stochastic gradient descent (definition)|SGD]], Nesterov momentum and [[Adam]]; on ImageNet, with SGD with momentum, the test curves do. The increasing-batch schedule needs far fewer parameter updates: about 29,000 against 80,000 on CIFAR-10, and under 6,000 against just over 14,000 on ImageNet. A hybrid schedule that increases the batch size at the first step and decays the learning rate afterwards matches both, and a ResNet-50 run that doubles the batch size after 30 of 90 epochs reaches the validation accuracy of the published schedule in under 30 minutes.

```quote
The three training curves are almost identical, despite showing marked drops as we pass through the first two steps (where the noise scale is reduced). These results suggest that it is the noise scale which is relevant, not the learning rate. [...] We conclude that we can achieve all of the benefits of decaying the learning rate in these experiments by instead increasing the batch size.
```

## Method

On CIFAR-10 the network is the "16-4" wide ResNet of the source, trained with ghost batch normalization at a ghost batch of 128 so that the mean gradient does not depend on the batch size, for the same number of epochs under all three schedules; the learning rate or the batch size falls or rises by a factor of five at the same steps (Section 5.1). The reported accuracies are the medians of five runs (Section 5.2). On ImageNet the schedules decay the noise scale by a factor of ten at epochs 30, 60 and 80, the batch size starts at 8192 and rises to 81920 at the first step in the increasing-batch schedule, and each schedule is run twice (Section 5.3). The ResNet-50 experiment of Section 5.4 doubles the batch size after 30 of 90 epochs and reaches the same validation accuracy of 76.1% in under 30 minutes.

## Remarks

- The equivalence is measured, not proved. The source explains it by the noise scale, which for $B \ll n$ is proportional to the learning rate over the batch size, and says that it is unclear to the authors whether the classical conditions for convergence of SGD are relevant in deep learning (Section 3).
- Increasing the momentum coefficient while scaling the batch size as $1/(1-\rho)$ reduces the number of updates further but slightly lowers test accuracy: 93.3% against 94.3% on CIFAR-10 (Section 5.2).
- The source caps the batch size at 5120 on CIFAR-10 and at 65536 on ImageNet, because the scaling rule is derived for $B \ll n$ (Sections 5.2 and 5.3).
- The equivalence is with the schedule it replaces: the paper's claim is that a decay schedule can be converted into a batch-size schedule, not that every pair of schedules with the same final noise scale gives the same curve.
