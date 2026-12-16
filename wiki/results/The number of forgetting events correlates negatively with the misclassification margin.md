---
type: result
summary: Over all training examples of CIFAR-10, the Spearman rank correlation between an example's number of forgetting events and its mean misclassification margin is -0.74, so frequently forgotten examples are forgotten at large margins.
rigor: empirical
provenance: published
source: "[[toneva2019empirical]]"
locator: "Section 4, Figure 9"
about: ["[[Example difficulty]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]]", "[[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

On [[CIFAR-10]] with a ResNet18 trained by stochastic gradient descent, the [[Forgetting count|forgetting count]] of an example measures how deeply it is misclassified when it is forgotten, not only how often. The mean over an example's forgetting events of its misclassification margin — the logit of the correct class minus the largest logit among the others, at the moment of the event, a negative quantity — has Spearman rank correlation $-0.74$ with the count, over all examples and five seeds: the examples that forget most often are forgotten at the largest margins.

```quote
The Spearman rank correlation between an example’s number of forgetting events and its mean misclassification margin is -0.74 (computed over 5 seeds, see corresponding 2D-histogram in Supplemental Figure 9). These results suggest that examples which are frequently forgotten have a large misclassification margin.
```

## Method

The ResNet18 with cutout of the source's CIFAR-10 setup, cross-entropy loss, stochastic gradient descent with Nesterov momentum, five seeds (the source states no epoch count for this experiment). The classification margin is computed at every forgetting event as the correct-class logit minus the largest logit among the other classes; its mean over the events of one example is correlated with the example's count by Spearman's rank correlation.

## Remarks

- The margin is measured at the events themselves, not at the end of training, so the correlation says that the flips happen when the network is far from the label, not that the final margin of a frequently forgotten example is small.
- The source reads the correlation as support for treating frequently forgotten examples as analogs of support vectors, whose removal changes the maximum-margin solution; the reading is the paper's, connected to [[soudry2018implicit]].
