---
type: result
summary: Of eight supervised pruning metrics benchmarked on ImageNet, only a few match the accuracy of the full dataset at 80 per cent of the data; most still beat a random subset.
rigor: empirical
provenance: published
source: "[[sorscher2022beyond]]"
locator: "Section 5 and Figure 5B"
assumes: ["[[ImageNet]]", "[[Score-based pruning algorithm]]", "[[Stochastic gradient descent with momentum]]"]
unreported: ["initialization", "objective"]
about: ["[[Data pruning and scaling laws]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On [[ImageNet]] with a ResNet-50, of the eight supervised [[Score-based pruning algorithm|score-based pruning algorithms]] compared, only a few match the top-5 accuracy of training on the full dataset when 80 per cent of the data is kept. Most lose accuracy at that compression level, though most still beat a uniformly random subset of the same size, and the memorization score is the strongest of the eight.

```quote
Despite the success of many of these metrics on smaller datasets, only a few still match performance obtained by training on the full dataset, when selecting a significantly smaller training subset (i.e. about $80\%$ of ImageNet). Nonetheless, most metrics continue to beat random pruning, with memorization in particular demonstrating strong performance (Fig. C).
```

## Method

- **Data and network.** ImageNet, with a ResNet-50 trained in the VISSL library at batch size 256 per replica, with stochastic gradient descent, Nesterov momentum 0.9, weight decay 0.001, and a learning rate decayed by a factor of ten at 30, 60, 90 and 100 epochs of the full dataset. All models were trained for the same number of iterations, 105 epochs on the full dataset.
- **Metrics.** Two influence scores, two EL2N scores, DDD, memorization, ensemble active learning and forgetting, each used to keep the 90, 80, 70 or 60 per cent of images with the highest score under the metric.
- **Class balance.** Every ImageNet experiment used a 50 per cent class balancing ratio, which the source says was needed because pruning amplifies class imbalance.
- **What is compared.** Top-5 validation accuracy against the fraction kept, for each metric and for a random subset, with the full-dataset accuracy as the reference; five models were trained per point for the final comparison.

## Remarks

- The comparison is at 80 per cent and below. The source does not report a compression level at which every metric fails.
- The eight metrics all use the labels. The source introduces two prototypicality metrics that do not, and reports that they match the best supervised metrics down to 70 to 80 per cent of the data kept (Section 6).
