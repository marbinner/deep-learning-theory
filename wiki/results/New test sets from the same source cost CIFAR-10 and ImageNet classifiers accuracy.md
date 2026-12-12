---
type: result
summary: On new test sets that repeat the collection procedures of CIFAR-10 and ImageNet, classifiers lose 3 to 15 and 11 to 14 percent accuracy, keep their ranking, and gain more on the new sets than on the old.
rigor: empirical
provenance: published
source: "[[recht2019imagenet]]"
locator: "Abstract and Figure 1"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]"]
unreported: [initialization, objective, algorithm, regime]
quantity: ["[[Classification error]]"]
about: ["[[Distribution shift]]"]
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

New test sets were built for CIFAR-10 and ImageNet by closely following the original collection procedures of the two datasets, and a broad range of trained classifiers — convolutional networks, random-feature models on CIFAR-10 and Fisher vectors on ImageNet — was evaluated on both the original and the new test sets. The classifiers lose accuracy: the drops are 3% to 15% on CIFAR-10 and 11% to 14% on ImageNet. Across the models, accuracy on the new test set is an increasing affine function of accuracy on the original test set with slope greater than one, about 1.7 for CIFAR-10 and 1.1 for ImageNet, and the relative order of the models is almost exactly preserved.

```quote
We build new test sets for the CIFAR-10 and ImageNet datasets. [...] We evaluate a broad range of models and find accuracy drops of 3% - 15% on CIFAR-10 and 11% - 14% on ImageNet. [...] The model accuracies closely follow a linear function with slope greater than 1 ($1.7$ for CIFAR-10 and $1.1$ for ImageNet).
```

## Method

The source repeated the data collection procedures of CIFAR-10 and ImageNet and built a new test set of 2,000 images for CIFAR-10, drawn from the Tiny Images dataset, and one of 10,000 images for ImageNet, drawn from Flickr; the ImageNet one is [[ImageNet-V2]]. It evaluated a broad range of published classifiers on the original test sets and on the new ones, with Clopper–Pearson confidence intervals for every accuracy, and fitted the relation between the two accuracies across the models with a linear fit, with a 95% confidence region from 100,000 bootstrap samples. The reported slopes are 1.7 for CIFAR-10 and 1.1 for ImageNet.

## Remarks

- For the deep architectures the source used code published online, relying on pre-trained models whenever possible and otherwise running the training commands from the respective repositories; it wrote its own implementations of the random-feature and Fisher-vector models, which it also released (Section 3.3).
- The drops are larger than the sampling error of the new test sets: a 95% confidence interval has size of at most $\pm 1\%$ on the 10,000-image ImageNet set and about $\pm 1.2\%$ on the CIFAR-10 set, and the paper rules out statistical error as the main explanation (Section 2 and Appendix B.2.1).
- The source argues against adaptive overfitting to the original test set as a cause, because the later models do not show diminishing returns, and attributes the drops mainly to a distribution gap between the original and the replicated data collection.
- The linear relation is a property of the models evaluated on these two benchmarks. The source fits it on accuracies and notes in Section 5.3 that a probit scaling fits the ImageNet data better.
- The evaluated models span several families — convolutional networks, random-feature models on CIFAR-10 and Fisher vectors on ImageNet — so the note names no single architecture in `architectures` beyond convolutional networks (Section 3).