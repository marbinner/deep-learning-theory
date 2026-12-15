---
type: result
summary: Across thousands of models trained on CIFAR-10, ImageNet, FMoW-WILDS, iWildCam-WILDS and YCB-Objects, probit accuracy on a shifted test set is an almost perfectly linear function of probit accuracy on the original one, R² 0.88 to 0.997.
rigor: empirical
provenance: published
source: "[[miller2021accuracy]]"
locator: "Section 3, Table 1 and Figure 1"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]"]
shows: ["[[Accuracy on the line]]"]
about: ["[[Distribution shift]]"]
models: []
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Models were trained on each of five datasets — [[CIFAR-10]], [[ImageNet]], FMoW-WILDS, iWildCam-WILDS and a pose-estimation testbed on YCB-Objects — and evaluated both in distribution and on a shifted test set: dataset reproductions (CIFAR-10.1, CIFAR-10.2, ImageNet-V2), shifts between benchmarks with the same labels (CINIC-10, STL-10), synthetic corruptions of the test images (the fog and brightness shifts of CIFAR-10-C, perturbed lighting and texture on YCB-Objects) and shifts in the wild (satellite imagery of FMoW-WILDS across years and regions, camera traps of iWildCam-WILDS). Across the models — more than 3,000 of them, from classical methods such as logistic regression, nearest neighbours, random forests and kernel machines to convolutional networks, vision transformers and self-supervised models — accuracy on the shifted test set is close to a fixed linear function of accuracy on the original test set once both are probit-transformed, with $R^2$ of the fitted line from 0.881 to 0.997 (0.995 for CIFAR-10 → CIFAR-10.1, 0.997 for CIFAR-10.2, 0.991 for CINIC-10, 0.995 for STL-10, 0.990 for the fog shift, 0.996 for ImageNet → ImageNet-V2, 0.984 for FMoW-WILDS, 0.881 for iWildCam-WILDS). The trend is not the diagonal: the shifted accuracies sit well below the in-distribution ones, yet still lie on the line.

```quote
We find linear trends for models in our testbed trained on five different datasets—CIFAR-10, ImageNet, FMoW-WILDS, iWildCam-WILDS, and YCB-Objects—and evaluated on distribution shifts that fall into four broad categories.
```

## Method

For each pair of distributions the source trained a set of models on samples from the original distribution alone, with different training-set sizes, architectures, random seeds and optimization algorithms; evaluated every model on test sets drawn from both distributions; and plotted the two accuracies of each model against each other, with both axes probit-transformed — the inverse of the standard normal CDF — with 95% Clopper–Pearson confidence intervals. The $R^2$ values are of linear fits in the probit domain (Table 1). The experiments involved more than 3,000 trained models and 100,000 test-set evaluations.

## Remarks

- The probit (or logit) scaling is what makes the trends precise: a quantity bounded in $[0, 1]$ can only show a linear trend over a bounded range, and the source reports the correlations are substantially more precise with the transformed axes (Section 2).
- On iWildCam-WILDS the ImageNet-pretrained models follow a different linear trend than the models trained from scratch, so the table reports the number of models and $R^2$ for the two groups separately (0.881 pretrained, 0.536 from scratch); Section 5 of the source is devoted to this.
- The source names four earlier studies that found the same kind of trend on dataset reproductions alone — Recht et al. (two papers) for CIFAR-10 and ImageNet, Yadav and Bottou for MNIST, and Miller et al. for SQuAD — and extends them to the shifts and models above (Section 8). The CIFAR-10 and ImageNet reproductions are [[New test sets from the same source cost CIFAR-10 and ImageNet classifiers accuracy|a result of this wiki]].
- The evaluated models span many families, so the note names in `architectures` only the two the source highlights as state of the art; the classical methods follow the same trend (Section 3).