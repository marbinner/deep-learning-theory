---
type: result
summary: Training only fresh linear classifiers on penultimate-layer representations of a ResNet50 pre-trained on CIFAR-100 finds far fewer memorized examples than training the full network.
rigor: empirical
provenance: published
source: "[[feldman2020what]]"
locator: "Section 3.6"
about: ["[[Memorization and the long tail]]"]
architectures: ["[[Convolutional networks]]"]
assumes: ["[[CIFAR-100]]"]
unreported: [algorithm, initialization, objective, regime]
review: draft
---

Let the memorization value of a training example be the drop in the accuracy on the example when it is removed from the training set, estimated by the subsampled estimator of [[Subsampled influence values are estimated by a few training runs]]. Then training 4,000 linear models on the penultimate-layer representations of a ResNet50 pre-trained on the full CIFAR-100 training set, with 70% of the training data, finds only 38 training examples with a memorization estimate above $0.25$, compared with 18,099 examples when the full ResNet50 models are trained; the linear models reach $75.8 \pm 0.1\%$ test accuracy against $72.3 \pm 0.3\%$ for the full models trained on the same data. The source reads its result as suggesting that most of the memorization is already present in the representation before the final layer: the trained representations of the memorized examples are close to those of other examples from the same class.

```quote
Finally, we explore a natural approach to speed up the computation of our estimator. We train a ResNet50 model on the full CIFAR-100 training set and take the output of the penultimate layer as the representation for each example. [...] Our experimental results suggest that this intuition is wrong. Specifically, the 4,000 linear models trained using 70% training data achieve $75.8\pm 0.1\%$ accuracy on the test set. In comparison, the ResNet50 model trained on the full training set, which is used to generate the representations, achieves $75.9\%$ test accuracy, and the 4,000 ResNet50 models trained on 70% training data achieve only $72.3\pm 0.3\%$ test accuracy. Moreover, there are only 38 training examples with memorization estimates above $0.25$ using linear models, compared with 18,099 examples using full ResNet50 models. This suggests that most of the memorization is already present in the representation before reaching the final layer.
```

## Method

The source trains a ResNet50 model on the full CIFAR-100 training set, takes the output of the penultimate layer as the representation of each example, and trains 4,000 linear classifiers on top of those representations from random initializations, each on 70% of the training data (Section 3.6, Figure 8). It compares the number of examples with a memorization estimate above $0.25$ and the test accuracy with those of 4,000 full ResNet50 models trained on 70% of the data. The linear models are trained with the same hyper-parameters as the ResNet50 models, except that they train for only 40 epochs due to fast convergence (Appendix B of the source).

## Remarks

- The result suggests that most of the memorization is already present in the representation before the final layer: training only a fresh linear head on the frozen representation finds far fewer examples with a high memorization estimate than training the full models, even though the frozen representation was trained on the full data.
- The finding also matters for the estimator: the cheap shortcut of computing the memorization values from a fixed representation misses almost all of the memorization that the full models show, which is the source's evidence that memorization does not mostly happen at the final layer.
- The experiment is on CIFAR-100 with a ResNet50; the source does not report the same comparison on the other datasets.
