---
type: result
summary: On MNIST, CIFAR-10 and SVHN, for a fixed test accuracy the number of training samples needed is higher for robust accuracy than for standard accuracy.
rigor: empirical
provenance: published
source: "[[schmidt2018adversarially]]"
locator: "Section 5.2 and Figure 2"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[SVHN]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]", "[[Loss function]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [initialization]
shows: ["[[Sample complexity gap of robust classification]]"]
quantity: ["[[Robust classification error]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On [[MNIST]], [[CIFAR-10]] and [[SVHN]], for a fixed test accuracy the number of training samples needed is higher for robust accuracy than for standard accuracy: the accuracy against an $\ell_\infty$ adversary rises more slowly with the size of the training set than the accuracy without one. On SVHN, where the training set is large enough for both curves to plateau, the standard accuracy reaches its maximum with significantly fewer samples than the robust accuracy.

```quote
The plots clearly demonstrate the need for more data to achieve adversarially robust generalization.
For any fixed test set accuracy, the number of samples needed is significantly higher for robust generalization.
In the SVHN experiments (where we have sufficient training samples to observe plateauing behavior), the natural accuracy reaches its maximum with significantly fewer samples than the adversarial accuracy.
```

## Method

The training sets are class-balanced random subsets of each dataset, nested so that each larger subset contains the smaller ones, and the networks are trained on each subset. For MNIST the network is the small convolutional network of the TensorFlow tutorial, with weight decay of 0.5; for CIFAR-10 it is a ResNet with four groups of residual layers of filter sizes 16, 16, 32 and 64 and five residual units each; for SVHN a network of the same kind with filter sizes 16, 64, 128 and 256. All are trained by [[Adversarial training|adversarial training]] with [[Projected gradient descent adversary|projected gradient descent]] as the inner maximization, 20 steps on MNIST and 10 on CIFAR-10 and SVHN, with step size $2.5\varepsilon/k$ for $k$ steps, and evaluated against a 20-step projected gradient descent adversary. The loss is the model's training loss, which the paper does not name, and the optimizer is [[Stochastic gradient descent (definition)|stochastic gradient descent]]. For each subset size and each test perturbation radius, the source reports the best accuracy over the training perturbation radius and the network capacity, and it reports the natural accuracy of the best naturally trained network separately.

The source reports no initialization, and the number of samples is the variable of the experiment rather than a condition on it.

## Remarks

- The observation is on the same three datasets for standard and robust accuracy, so the comparison does not rest on a difference between tasks.
- The curves are plots of accuracy against the number of samples, reported in Figure 2 of the source; the paper does not give a fitted exponent for the growth.
- The paper reports that on CIFAR-10 no method reached more than about 50% robust accuracy at the time, so the CIFAR-10 curves do not plateau, and the comparison of the two accuracies there is between two rising curves.
- The paper reads this as evidence that the difficulty of robust training is partly a shortage of samples, not only a property of the training procedure; it does not claim that the gap is of a particular size on these datasets.
