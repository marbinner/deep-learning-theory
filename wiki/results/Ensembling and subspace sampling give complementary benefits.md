---
type: result
summary: On CIFAR-10 with a MediumCNN, an ensemble that also samples a subspace within each member's trajectory beats either ensembling or subspace sampling alone, and the benefit of ensembling is higher for more diverse members.
rigor: empirical
provenance: published
source: "[[fort2019deep]]"
locator: "Section 5 and Figure 8"
assumes: ["[[CIFAR-10]]", "[[Adam]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective]
uses: ["[[Ensemble predictor]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

On [[CIFAR-10]] with a MediumCNN trained with [[Adam]], [[fort2019deep]] compare four predictors as the ensemble size grows: the single trained solution, the average of the predictions of subspace samples around that solution, an [[Ensemble predictor|ensemble]] of independently initialized runs, and an ensemble that additionally samples a subspace within each member's trajectory. The source reports that subspace sampling and ensembling provide complementary benefits, and that the relative benefits of ensembling are higher as it averages predictions over more diverse solutions; the plot of Figure 8 shows the fourth predictor lowest in error across the ensemble sizes compared.

```quote
The results validate our hypothesis that (i) subspace sampling and ensembling provide complementary benefits, and (ii) the relative benefits of ensembling are higher as it averages predictions over more diverse solutions.
```

## Method

The comparison is Figure 8 of the source: the accuracy of the predictors against the ensemble size, on CIFAR-10 with a MediumCNN (channels 64, 128, 256, 256, 40 epochs, [[Adam]], batch size 128, dropout 0.1); the source measures accuracy and Brier score on its benchmarks (Section 3). Each subspace method contributes 10 samples per member; samples whose validation accuracy is below $0.65$ are rejected, and the CIFAR-10 experiment uses a rank-4 PCA approximation of the random samples. The source also compares weight averaging over the last few epochs as a within-mode point estimate (Section 5), and repeats the comparison on CIFAR-10-C and ImageNet with ResNet50v2 (Figures 9 and 10), where the Jensen–Shannon divergence between samples is highest for independent initializations.

## Remarks

- The measurement is on the benchmarks of the source and at the sizes of its experiment; the rejection of samples below $0.65$ validation accuracy keeps the subspace samples competitive and is part of the comparison.
- The statement reports the comparison of the four predictors; it does not say that the benefit of subspace sampling over the single solution is large in absolute terms — the source itself reports that the relative gains of weight averaging are smaller when the individual models converge to a better optimum within each mode (Section 5).
- The finding that the relative benefits of ensembling are higher over more diverse solutions is the second of the two the source states; the source does not say in words that the ensemble-plus-subspace predictor is the best of the four, and that reading belongs to the plot of Figure 8, which the statement attributes to the figure.
- This is an observation about [[Convolutional networks]] on CIFAR-10, not a theorem about deep networks in general.