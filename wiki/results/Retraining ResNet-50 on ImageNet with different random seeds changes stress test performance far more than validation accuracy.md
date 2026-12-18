---
type: result
summary: "Among 50 ResNet-50 models trained on ImageNet differing only in random seed, the spread of accuracy on some ImageNet-C corruptions is an order of magnitude larger than on the validation set, and weakly correlated with it."
rigor: empirical
provenance: published
source: "[[damour2020underspecification]]"
locator: "Section 5, 5.1 and 5.2, Tables 1 and 2"
assumes: ["[[ImageNet]]", "[[ImageNet-C]]", "[[ObjectNet]]"]
architectures: ["[[Convolutional networks]]"]
shows: ["[[Underspecification]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Training 50 [[ResNet-50]] models on [[ImageNet]] with identical pipelines that differ only in their random seed yields predictors whose validation accuracy is tightly constrained at $75.9\% \pm 0.11$ top-1, but whose accuracy on some [[ImageNet-C]] corruptions at level 5 varies an order of magnitude more: on the pixelate corruption the ensemble standard deviation is $0.024$ against $0.001$ on the validation set (Table 1). Within this ensemble, the correlation between validation accuracy and accuracy on each stress test is weak: all 95% confidence intervals for the Pearson correlation contain zero, and the Spearman rank correlations of Figure 5 are likewise weak. The same holds for 30 BiT models fine-tuned from a common checkpoint with different fine-tuning seeds and initialization distributions: validation accuracy $86.2\% \pm 0.09$. On ObjectNet the variability of the two ensembles is likewise larger than on the standard test set — the ensemble standard deviation is 2 times the standard test set's for ResNet-50 and 5 times for BiT — and the predictors of both ensembles disagree far more often on ObjectNet than on ImageNet (Table 2).

```quote
Specifically, we construct ensembles of the ResNet-50 and BiT models to stress test: we train 50 ResNet-50 models on ImageNet using identical pipelines that differ only in their random seed, 30 BiT models that are initialized at the same JFT-300M-trained checkpoint, and differ only in their fine-tuning seed and initialization distributions (10 runs each of zero, uniform, and Gaussian initializations). On the ImageNet validation set, the ResNet-50 predictors achieve a $75.9\%\pm 0.11$ top-1 accuracy, while the BiT models achieve a $86.2\%\pm 0.09$ top-1 accuracy. [...] For both the ResNet-50 and BiT models, variation on some ImageNet-C tasks is an order of magnitude larger than variation in iid performance. Furthermore, within this ensemble, there is weak sample correlation between performance on the iid test set and performance on each benchmark stress test, and performance between tasks (all 95% CI's for Pearson correlation using $n=50$ and $n=30$ contain zero, see Figure 5).
```

## Method

Empirical. The source trains 50 ResNet-50 models on ImageNet with identical pipelines differing only in random seed, and 30 ResNet-101x3 BiT models initialized at the same JFT-300M-trained checkpoint, differing only in fine-tuning seed and initialization distribution (10 runs each of zero, uniform and Gaussian initializations) (Section 5). Evaluation is on the ImageNet validation set and on two stress tests: ImageNet-C, which applies synthetic corruptions such as pixelation or simulated snow at five intensity levels (the source shows level 5), and ObjectNet, a crowdsourced benchmark that varies the settings and configurations in which ImageNet classes are observed (Section 5). Ensemble means and standard deviations of accuracy are in Table 1; disagreement proportions between pairs of predictors are in Table 2; the correlation analysis reports the Spearman rank correlations of predictor performance plotted in Figure 5 (Section 4) and the Pearson correlations whose 95% confidence intervals all contain zero (Section 5.1).

## Remarks

- The source reads the variability as evidence that the inductive biases relevant to the corruptions are so weakly differentiated by the in-distribution task that changing random seeds can return predictors with substantially different stress test performance (Section 5.3).
- On ObjectNet the variability of predictor accuracies is large against a permutation-test baseline ($p = 0.002$ for ResNet-50 and $p = 0.000$ for BiT), while on the standard test set the variability is typical of randomly distributed errors ($p = 0.203$ and $p = 0.474$); the source interprets these p-values as descriptive statistics (Section 5.2).
- The underspecification persists in the BiT models, which scale up both data and model size; the source suggests that as models scale up, underspecified dimensions may account for a larger proportion of the headroom for improving out-of-distribution performance (Section 5.3).