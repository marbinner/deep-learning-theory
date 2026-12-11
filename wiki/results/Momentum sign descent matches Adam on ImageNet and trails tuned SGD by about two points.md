---
type: result
summary: On ImageNet with ResNet-50 v2, sign descent on a momentum average reaches about the test accuracy of Adam, better than SGD without weight decay and about two points below SGD with a tuned weight decay.
rigor: empirical
provenance: published
source: "[[bernstein2018signsgd]]"
locator: "Section 5, Figure 3"
assumes: ["[[ImageNet]]", "[[Sign descent (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective]
review: draft
---

Train ResNet-50 v2 on [[ImageNet]] with Signum, the momentum version of [[Sign descent (definition)|sign descent]] that takes the sign of a running average of the stochastic gradients, and with [[Adam]]. With the step size and the weight decay tuned on a separate validation split, and with the other hyperparameters, the learning-rate schedule, the initialization and the data augmentation taken from an SGD implementation, Signum reaches a test accuracy approximately equal to Adam's. It is better than SGD without weight decay and about two percentage points worse than SGD with a well-tuned weight decay. The source reports the same comparison on CIFAR-10 and says that Signum's performance rivals Adam's in all its experiments. It says that its experiments were conducted in the small-batch regime (Section 3).

```quote
Initial learning rate and weight decay were tuned on a separate validation set split off from the training set and all other hyperparameters were chosen to be those found favourable for SGD by the community. There is a big jump at epoch 95 when we switch off data augmentation. Signum gets test set performance approximately the same as Adam, better than SGD with out weight decay, but about 2% worse than SGD with a well-tuned weight decay.
```

## Method

The source trains ResNet-50 v2 on ImageNet and compares the test accuracy of Signum with that of Adam and of SGD with and without weight decay (Figure 3). The step size and the weight decay are the only hyperparameters tuned for Signum; the momentum, the initialization, the schedule and the augmentation are those of an SGD implementation. The source also reports a grid search over hyperparameters for ResNet-20 on CIFAR-10, which it says supports a similarity between signSGD and Adam (Appendix A and Figure A.4).

## Remarks

- The source writes the optimizer as Signum; this note calls it the momentum version of sign descent, as the source does (Algorithm 2 and Section 5).
- The result is an observation on one ImageNet model from one set of runs. The source says that it did not tune the momentum, the initialization, the schedule or the augmentation for Signum, and that neither standard weight decay nor the suggestion of Loshchilov and Hutter closed the gap with SGD (Section 6).
- The paper reports the accuracy in a figure and gives no table of the numbers, so the two-point gap is its own reading of the curves (Section 5).
