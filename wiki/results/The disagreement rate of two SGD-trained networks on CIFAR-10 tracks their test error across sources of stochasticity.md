---
type: result
summary: On ResNet variants trained with momentum SGD, the test error of two runs plotted against their disagreement rate lies near the diagonal for every source of stochasticity, from different initializations to disjoint training halves.
rigor: empirical
provenance: published
source: "[[jiang2022assessing]]"
locator: "Section 3, Figures 1 to 4"
assumes: ["[[Two independent runs of one stochastic training algorithm]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[SVHN]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
shows: ["[[Generalization disagreement equality]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

Train two networks of the same architecture on the same dataset with two different random seeds and measure the rate at which their one-hot predictions disagree on unlabelled test data: the rate is close to the test error of either network. [[jiang2022assessing]] report this on variants of Residual Networks, convolutional networks and fully connected networks trained with momentum SGD on CIFAR-10, CIFAR-100 and SVHN, for four sources of stochasticity — different initialization (DiffInit), different data order (DiffOrder), disjoint halves of the training data (DiffData), and both (AllDiff). In every scatter plot of test error against disagreement the points lie close to the diagonal $y = x$: between $y = x$ and $y = 0.9x$ for AllDiff and DiffData, and between $y = x$ and $y = 1.3x$ for DiffInit and DiffOrder, where the disagreement drops slightly because the two models see the same data; the $R^2$ and Kendall's $\tau$ coefficients of a scatter plot over all the models are generally above $0.85$, and counted separately for the data-augmented and the non-augmented models they fall to around $0.7$ and $0.6$ in DiffOrder (its Section 3 and Appendix D.8). The disagreement rate tracks even minute variations in the test error induced by varying hyperparameters such as width, depth and batch size.

> [!notation]
> - $\tau$ — Kendall's $\tau$, the rank-correlation coefficient between the disagreement rate and the test error across the points of one scatter plot.

```quote
However, in all these scatter plots, we observe that test error and disagreement error lie very close to the diagonal line $y=x$ across different sources of stochasticity, while only slightly deviating in DiffInit/Order. In particular, in AllDiff and DiffData, the points typically lie between $y=x$ and $y=0.9x$ while in DiffInit and DiffOrder, the disagreement rate drops slightly (since the models are trained on the same data) and so the points typically lie between $y=x$ and $y=1.3x$. [...] Indeed, we observe that these quantities are high in all the settings, generally above $0.85$. [...] If we focus only on the data-augmented or the non-data-augmented models, $R^{2}$ tends to range a bit lower, around $0.7$ and $\tau$ around 0.6 (see Appendix D.8).
```

## Method

Each architecture variation is one hyperparameter configuration of a ResNet variant (width multiplier, initial learning rate, weight decay, minibatch size, data augmentation; Appendix C.1), and all models are trained to (near) interpolation: SGD with momentum $0.9$, the learning rate decaying $10\times$ every 50 epochs, training stopped when the training accuracy reaches $100\%$ (Appendix C.1). For each configuration the source trains two copies that differ in the stated sources of stochasticity, and plots the test error of the first run against the disagreement rate of the pair on the test set; the disagreement rate is the fraction of the test data on which the one-hot predictions of the two models do not match (Section 3). The same measurement on a 2000-example subset of CIFAR-10 and on CIFAR-100, where the test error reaches $0.5$ to $0.6$, shows the same behaviour with somewhat wider spread (its Section 3, Figures 3 and 4).

## Remarks

- The finding is about the pair as a whole: the definition of the equality is an expectation over the runs of the algorithm, and the source notes that a two-model ensemble is poorly calibrated even where the equality holds, which it takes to suggest that the variance of the disagreement and of the test error over the runs is unusually small; what it reports in its Tables 1 and 3 is that the variance of the test error is small and that the variance of the disagreement is approximately equal to it (its Section 4 and Appendix B.2).
- The behaviour persists at high test error: on CIFAR-100 and on a 2000-example subset of CIFAR-10, where the test error is $0.5$ to $0.6$, the points lie in $y = (1 \pm 0.1)x$ for AllDiff and DiffData and in $y = (1 \pm 0.3)x$ for DiffInit and DiffOrder (its Section 3).
- Under distribution shift the picture is less complete: on pairs of ResNet50s trained on one domain of PACS and evaluated on the others, the equality holds approximately for most source-target pairs, with three exceptions among the ImageNet-pre-trained models (its Section 3, Figure 5).
- [[kirsch2022note]] reproduce the flatness of the gap on an ensemble of WideResNet-28-10 models trained on CIFAR-10 and evaluated on CIFAR-10 and the shifted CINIC-10, and find the test error grows almost linearly with the disagreement while the gap stays flat (its Section 5, Figure 1).