---
type: result
summary: In the coupled-network study on CIFAR-10 and SVHN, most measures predict the effect of the training-set size, width and depth changes defeat all of them, and norm-based measures do best when the learning rate changes.
rigor: empirical
provenance: published
source: "[[dziugaite2020search]]"
locator: "Section 1 (Contributions) and Section 6, Figure 1"
assumes: ["[[CIFAR-10]]", "[[SVHN]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Stochastic gradient descent with momentum]]", "[[Training stops at a fixed cross-entropy]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Empirical evaluation of generalization measures]]"]
review: draft
---

In the grid of environments of [[No generalization measure is robust across every hyperparameter change]] — convolutional networks on [[CIFAR-10]] and [[SVHN]], trained by [[Stochastic gradient descent with momentum|momentum SGD]] without [[No explicit regularization|explicit regularization]] to a training [[Cross-entropy loss|cross-entropy]] of $0.01$, with learning rate, width, depth, dataset and training-set size varied — the source reports how the 24 measures stand to each kind of intervention on one hyperparameter:

- Most, though not all, measures correctly predict the direction of the change in the [[Generalization gap (definition)|generalization gap]] when the training-set size changes. Some Frobenius-based bounds grow with the training-set size in some cases, mostly for shallow and narrow networks, so that their sign-error is high there.
- Changing the width or the depth defeats every measure. For width, the gap changes very little at the widths studied, which are all overparameterized, and only 328 of the 4,000 width environments remain after the pairs whose gap difference is below the Monte Carlo noise are discarded. Some PAC-Bayes measures do better in some depth environments, for example when the depth changes from 3 to 4 blocks.
- Norm-based measures outperform the other measures when the learning rate changes.

```quote
To better understand the measures, we evaluate them in families of environments defined by interventions to a single hyperparameter. We find: (i) most, though not all, measures are good at robustly predicting changes due to training set size; (ii) robustly predicting changes due to width and depth is hard for all measures, though some PAC Bayes-based measures are robust across a large fraction of the environments tested; (iii) norm-based measures outperform other measures at learning rate interventions.
```

## Method

The environments, the runs and the sign-error are those of [[No generalization measure is robust across every hyperparameter change]]: each environment is a pair of settings that differ in one hyperparameter, with 100 pairs of runs, pairs below the Monte Carlo noise level discarded, and the measure's sign-error computed as a weighted empirical average. The subsets reported are the environments of one hyperparameter: training-set size, width, depth and learning rate (Section 6, Figure 1). The depth of a model is the number of blocks of three convolutional layers, and the width is the number of filters per layer divided by 25 (Appendix C.1). The 328 of 4,000 width environments is the count the source reports after filtering (Section 6).

## Remarks

- The finding is a statement about the environments of this grid, not about every possible change of width or depth; the source says that the networks are all overparameterized at the widths studied, which is why the gap barely moves with width (Section 6).
- The source reads the failures on depth as concentrated in CIFAR-10, where the smaller networks overfit, and reports that on SVHN some measures, such as the path norm, become robust on depth environments (Section 6 and Appendix D.1).
- The source states that its average-case results are not directly comparable with those of [[jiang2020fantastic]], because it combines the two datasets, filters Monte Carlo noise and uses different hyperparameter ranges, and that on CIFAR-10 no measure has an average-case performance much better than a coin flip on depth while the earlier study found measures that do well there (Section 6).
- The initialization is not reported by the source.