---
type: result
summary: On MNIST, CIFAR-100 and ImageNet, removing the memorized training examples lowers the test accuracy more than removing the same number of randomly chosen examples, so the memorized examples carry more marginal utility.
rigor: empirical
provenance: published
source: "[[feldman2020what]]"
locator: "Section 3.2"
about: ["[[Memorization and the long tail]]"]
architectures: ["[[Convolutional networks]]"]
assumes: ["[[MNIST]]", "[[CIFAR-100]]", "[[ImageNet]]"]
unreported: [algorithm, initialization, objective, regime]
review: draft
---

Let the memorization value of a training example be the drop in the accuracy on the example when the example is removed from the training set, as estimated by the subsampled estimator of [[Subsampled influence values are estimated by a few training runs]]. Then, on MNIST, CIFAR-100 and ImageNet, removing the examples with a memorization value above a given threshold lowers the test accuracy more than removing the same number of randomly chosen examples: the memorized examples have higher marginal utility than a random set of the same size. The likely reason, as the source states, is that most randomly chosen examples are easy and have no marginal utility.

```quote
Fig. 2 demonstrates the significant effect that the removal of memorized examples from the dataset has on the test set accuracy. One could ask whether this effect is solely due to the reduction in number of available training examples as a result of the removal. To answer this question we include in the comparison the accuracy of the models trained on the identical number of examples which are chosen randomly from the entire dataset. Remarkably, memorized examples have higher marginal utility than the identical number of randomly chosen examples. The likely reason for this is that most of the randomly chosen examples are easy and have no marginal utility.
```

## Method

The source trains models on MNIST, CIFAR-100 and ImageNet, estimates the memorization value of every training example with the subsampled estimator, removes the examples above a threshold, and compares the test accuracy of the retrained model with that of a model trained on the same number of randomly chosen examples. The comparison is over the fraction of the training set removed, and is repeated for the three datasets (Section 3.2, Figure 2). The source does not report the exact architecture, the optimizer or the number of training runs for these experiments in the main text.

## Remarks

- The result is the empirical test the source itself frames: it designs the experiments "to test the key ideas in this theory", the long tail theory of [[feldman2020does]], and the memorized examples are the ones whose removal hurts the test accuracy most, which is what it means for them to carry the marginal utility.
- The comparison controls for the reduction in the number of training examples: the randomly chosen examples are the same number, so the effect is not only the loss of data.
- The source reports the effect on the three datasets without reporting the architecture or the training details in the main text; the setup of the networks is in Appendix B of the source, which states the architectures and the training procedure used for the memorization measurements.
