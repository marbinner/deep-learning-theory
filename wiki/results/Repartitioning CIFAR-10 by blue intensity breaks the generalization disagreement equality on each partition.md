---
type: result
summary: "Sorting CIFAR-10 images into five groups by blue intensity and training on each makes the accuracy-agreement difference vary across groups, largest in the middle one; merging classes leaves it unchanged."
rigor: empirical
provenance: published
source: "[[jiang2023joint]]"
locator: "Section 6, Table 1"
assumes: ["[[CIFAR-10]]", "[[Two independent runs of one stochastic training algorithm]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
about: ["[[Deep ensembles]]"]
review: draft
---

The generalization disagreement equality can be broken by intervening on the data alone. [[jiang2023joint]] sort the CIFAR-10 images into five equally sized groups by the proportion of blue in their total color intensity, train the ResNet18 procedure of [[jiang2022assessing]] on each group, and measure accuracy and agreement of pairs of models: the difference between them varies strongly across the groups, $0.08$ in the least blue group and $0.07$ in the second, $0.10$ in the middle one — its accuracy $0.59$ against $0.62$ in the least blue and $0.70$ in the most blue — and back to $0.05$ in the two groups of highest blue intensity, against $0.04$ to $0.05$ for the full dataset (their Table 1, where the groups are the quintiles of blue intensity, the first the least blue). Merging the classes into $2$, $3$ or $5$ superclasses changes the accuracy and the agreement but not their difference, staying near $0.04$ to $0.05$, as the paper's framework predicts. Since each blue-intensity group is still an i.i.d. dataset, the violation on a group implies the ensemble of its models is not calibrated on it: the authors believe this to be the first direct, non-adversarial construction of natural data on which a deep ensemble is not well calibrated in distribution, from a dataset on which it usually is.

```quote
We observed that the accuracy-agreement differences of different data partitions are drastically different, corroborating the prediction made by the theoretical framework. [...] It is worth noting that, unlike the setting of Kirsch and Gal [32], each group is still i.i.d. Therefore, the violation of GDE immediately implies that the ensemble is not calibrated on the data partition (Theorem 4.2 of Jiang et al. [29]). We believe this is the first direct, non-adversarial construction of natural datasets where a deep ensemble is not well-calibrated in-distribution from a dataset on which the deep ensemble is usually well-calibrated.
```

## Method

The models are ResNet18 trained as in [[jiang2022assessing]] — initial learning rate $0.1$, weight decay $0.0001$, minibatch size $100$, no data augmentation (their Appendix F) — on each group, with 6 random seeds per intervention. The blue intensity of an image is the sum of its blue channel over the sum of all three channels; the groups are the quintiles of this value over the training set, and the test images are assigned by the same thresholds computed on the training data (their Appendix E.8). Accuracy and agreement are averaged over pairs of the trained models; the table reports the averages and, in the paper's Table 2, their standard deviations.

## Remarks

- The intervention that breaks the equality is on the covariate distribution: the framework of the paper reads the groups as differing in the number of rare features they contain, and the merging experiment — which changes the labels but not the features — leaves the difference unchanged.
- The violation on a group is a statement about the ensemble trained on that group; the source does not report whether the equality holds for models trained on the full dataset and evaluated on a group.
- The result is one dataset and one kind of intervention; its generality is a prediction of the paper's framework, not a measurement.