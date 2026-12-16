---
type: result
summary: "On an ensemble of 25 WideResNet-28-10 models trained on CIFAR-10, the calibration errors grow as the predicted error grows, in distribution and under the shift to CINIC-10, while the accuracy-disagreement gap stays flat."
rigor: empirical
provenance: published
source: "[[kirsch2022note]]"
locator: "Section 5, Figure 1"
assumes: ["[[CIFAR-10]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm, regime]
about: ["[[Deep ensembles]]", "[[Calibration]]"]
review: draft
---

The calibration that implies the generalization disagreement equality deteriorates exactly where the equality is interesting. [[kirsch2022note]] examine an ensemble of 25 WideResNet-28-10 models trained on CIFAR-10 and evaluated on the CIFAR-10 test set and on the test set of CINIC-10, a distribution shift of downscaled ImageNet samples for the same classes. They threshold the evaluation set on increasing levels of the predicted error — the disagreement rate of the ensemble — and measure the ECE, the [[Class aggregated calibration error|CACE]] and the class-wise calibration error above each threshold: all three deteriorate as the disagreement grows, both in distribution and under the shift, and are worse under the shift overall; the same holds on ImageNet and PACS (their Appendix E.2). Meanwhile the gap between the test error and the disagreement — the GDE gap — stays almost flat, and the test error grows almost linearly with the disagreement up to a bias. Their conclusion: the empirical regularity is real, but "they are not explained by the proposed calibration metrics".

```quote
We observe that all calibration metrics, ECE, CACE and CWCE, deteriorate under increasing disagreement, both in distribution and under distribution shift, and also worsen under distribution shift overall. [...] At the same time, the ‘GDE gap’, which is the actual gap between test error and predicted error, flattens, and the test error develops an almost linear relationship with the predicted error (up to a bias). This shows that there seem to be intriguing empirical properties of deep ensemble as observed previously (Nakkiran & Bansal, 2020; Jiang et al., 2022). However, they are not explained by the proposed calibration metrics77
```

## Method

The ensemble has 25 WideResNet-28-10 members trained on CIFAR-10 with the setup of Mukhoti et al. (2021) (their Appendix E.1). The rejection plots of their Figure 1 threshold the evaluation data on increasing predicted error: the mean predicted error is on the horizontal axis, and each calibration metric and the test error are computed on the points above the threshold. The training setup follows Mukhoti et al. (2021); the note does not state the initialization or the optimizer hyperparameters of the members in its text.

## Remarks

- The measurement is of one ensemble on two evaluation sets, plus ImageNet and PACS in the appendix; the claim is about those measurements.
- The note's point is about the explanation, not the phenomenon: the flatness of the GDE gap and the linear relation between test error and disagreement are evidence for the observations of Nakkiran and Bansal (2020) and Jiang et al. (2022), which the note's abstract calls a reproduction.
- Since the calibration metrics change with the quantity of interest and measuring them needs labels, the note concludes that bounding the test error by the calibration error reintroduces the need for labels on the evaluated distribution (its Section 1 and Section 5).