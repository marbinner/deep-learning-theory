---
type: result
title: "Independent initializations achieve a better diversity–accuracy trade-off than subspace sampling"
summary: In the diversity-accuracy plane, independently initialized solutions trade accuracy for prediction diversity better than subspace sampling around one solution on three datasets, and the separation grows with the difficulty of the task.
rigor: empirical
provenance: published
source: "[[fort2019deep]]"
locator: "Section 4.3 and Figures 6 and 7"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[ImageNet]]", "[[Adam]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective]
uses: ["[[Ensemble predictor]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

In the diversity–accuracy plane, where the diversity of a candidate solution is the fraction of test points on which its predictions differ from the predictions of the solution it was compared with, divided by $1 - a_{\mathrm{cand}}$ where $a_{\mathrm{cand}}$ is the accuracy of the candidate, [[fort2019deep]] compare the solutions of three procedures on three datasets — CIFAR-10 with the SmallCNN, MediumCNN and ResNet20v1, CIFAR-100 with a ResNet20v1, and ImageNet with a ResNet50v2 — each trained with its own optimizer: the CIFAR networks with [[Adam]] and the ImageNet network with momentum (Section 3). The procedures are the solution at the end of one training run, samples of the four subspace methods built around that run, and the solutions of independently initialized and trained runs. The independently initialized solutions achieve a better trade-off than the subspace samples on every dataset and architecture the source shows, and the source reports that the separation between the two families grows the more difficult the problem and the more powerful the network.

```quote
Figure 6 shows the results on CIFAR-10. Comparing these subspace points (colored dots) to the baseline optima (green star) and the optima from different random initializations (denoted by red stars), we observe that random initializations are much more effective at sampling diverse and accurate solutions, than subspace based methods constructed out of a single trajectory. The results are consistent across different architectures and datasets.
```

## Method

The diversity score is the fraction of test points on which two functions predict different labels, written `d_{\mathrm{diff}}` by the source, divided by $1 - a_{\mathrm{cand}}$, the factor that accounts for a low-accuracy candidate reaching high diversity by chance; the source checks that the conclusions are the same with the KL-divergence and other distances between the output distributions. The plot of Figure 6 is on CIFAR-10 with the three architectures of Section 3, each trained with [[Adam]]; Figure 7 repeats it on CIFAR-100 with a ResNet20v1 trained with [[Adam]] and on ImageNet with a ResNet50v2 trained with momentum, the optimizer the source uses for that dataset (Section 3). The subspace samples are the four methods of Section 4.2; the source derives idealized lower and upper limits of the curves in Appendix D.

> [!notation]
> - $a_{\mathrm{cand}}$ — the accuracy of the sampled solution on the test set, the quantity the diversity score is normalized by.

## Remarks

- The claim is about the trade-off the two families of solutions reach, read off the plots; the source states no number for the separation and no significance test on it.
- The optimizers are not two conditions of one measurement: the source trains every CIFAR network with [[Adam]] and the ImageNet network with momentum (Section 3), so the statement holds under Adam on CIFAR-10 and CIFAR-100 and under momentum on ImageNet, each with the dataset named beside it.
- The normalization of the diversity score matters for the reading: a low-accuracy candidate can reach high diversity by chance, and the source accounts for it by the factor $1 - a_{\mathrm{cand}}$; the statement repeats the source's own construction.
- The separation "grows with the difficulty and the power of the network" is the source's reading of Figures 6 and 7 across the three datasets; it is not a statement about the trend in any one of them.
- This is an observation about [[Convolutional networks]] on these datasets, not a theorem; the source itself frames the diversity–accuracy plane as a way to compare methods rather than as a measure of a property of the loss landscape.