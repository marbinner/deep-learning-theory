---
type: result
summary: Permutation matching followed by averaging reaches zero-barrier linear mode connectivity on MNIST and wide ResNets on CIFAR-10, lowers the ImageNet barrier by 67%, and improves as width grows.
rigor: empirical
provenance: published
source: "[[ainsworth2023git]]"
locator: "Sections 5.1 and 5.3, and Figure 4"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[ImageNet]]", "[[Adam]]", "[[Stochastic gradient descent with momentum]]", "[[Independent random initializations]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
shows: ["[[Linear mode connectivity modulo permutation]]"]
quantity: ["[[Loss barrier along a linear path]]"]
unreported: [objective]
review: draft
---

[[ainsworth2023git]] train two models from different random initializations and different batch orders, choose a [[Permutation alignment of two networks|permutation alignment]] of one to the other, and measure the loss along the segment from the first to the aligned second. On [[MNIST]] the aligned segment has zero [[Loss barrier along a linear path|loss barrier]] for all three of their matching methods, and for weight matching and the straight-through estimator the test loss along it is convex, so the midpoint is better than either endpoint. On [[CIFAR-10]] the same procedure reaches zero barrier between two wide ResNet-20 models, and on [[ImageNet]] it falls short of zero but lowers the barrier by 67% relative to naive interpolation. The width ablation on [[CIFAR-10]] finds that models of the standard width did not appear to show linear mode connectivity after matching — the paper says this may be a failure of the matching or may require an invariance other than permutation symmetry — while wider models lowered the barrier all the way to zero.

```quote
On the other hand, the methods introduced in Section 3 can achieve much better barriers. We achieve zero-barrier linear mode connectivity on MNIST with all three methods, although activation matching performs just slightly less favorably than weight matching and straight-through estimator (STE) matching. [...] On ImageNet we fall short of zero-barrier connections, although we do see a 67% decrease in barrier relative to naïve interpolation. As we demonstrate in Section 5.3, we can achieve zero-barrier LMC on CIFAR-10 with large ResNet models. [...] A clear relationship emerges between model width and linear mode connectivity, as measured by the loss barrier between solutions. Although $1\times$-sized models did not seem to exhibit linear mode connectivity, we found that larger width models decreased loss barriers all the way to zero.
```

## Method

Two models of one architecture are trained independently, from different random initializations and with different batch orders. The multilayer perceptrons have three hidden layers of 512 units and are trained with [[Adam]] at learning rate $10^{-3}$; the VGG-16 and ResNet-20 models on [[CIFAR-10]] use layer normalization in place of batch normalization and are trained with [[Stochastic gradient descent with momentum|SGD with momentum]] $0.9$, weight decay $5\times10^{-4}$ and a cosine schedule with linear warm-up; the ImageNet ResNet-50 models use standard batch normalization, whose statistics are recomputed after the interpolation. The barrier is measured along $(1-\tau)\theta_1 + \tau\varpi(\theta_2)$ for $\tau \in [0,1]$, and the width ablation trains VGG-16 and ResNet-20 at several width multipliers (Section 5.3 and Figure 4).

> [!notation]
> - $	au$ — the position along the linear interpolation, from $0$ at the first network to $1$ at the second.
> - $\varpi$ — a permutation symmetry of the network: one permutation matrix for each hidden layer.

## Remarks

- The result is empirical: the barriers are measurements on the listed architectures, datasets and optimizers, not theorems. The paper's own counterexample shows that the property is not a consequence of the architecture alone.
- The source does not name the training loss in the main text, so `objective` is unreported here. The tasks are classification on the three datasets, and the losses are the usual ones for those datasets, but the note does not assume a particular one.
- The paper reports the width multipliers and the training times, but the wiki has no condition on the regime that these experiments share, so `regime` is left out rather than recorded as a condition. The finding is about the widths it tried and says nothing about a limit.
- The source measures the barrier with the mean of the two endpoint losses (Definition 2.2 of the source), while the wiki's [[Loss barrier along a linear path|loss barrier]] subtracts the linear interpolation of the endpoint losses. The two agree when the endpoint losses are equal, which is the case for the trained models here; [[entezari2022role]] notes that its definition and the mean form agree when the two endpoint losses are equal.
- On [[ImageNet]] the barrier is not zero, and the paper suggests that a larger width would lower it. That is a hypothesis of the source, not a measurement.
- The zero-barrier result on [[MNIST]] holds for all three matching methods; on CIFAR-10 and ImageNet the paper reports the weight-matching and straight-through results, and activation matching is slightly worse on MNIST.
