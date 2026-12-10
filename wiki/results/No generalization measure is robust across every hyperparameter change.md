---
type: result
summary: Over 1,600,000 paired comparisons of CIFAR-10 and SVHN networks, each of the 24 generalization measures evaluated always predicts the wrong direction of change in generalization in at least one environment.
rigor: empirical
provenance: published
source: "[[dziugaite2020search]]"
locator: "Section 6 and Figure 1"
assumes: ["[[CIFAR-10]]", "[[SVHN]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Stochastic gradient descent with momentum]]", "[[Training stops at a fixed cross-entropy]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Empirical evaluation of generalization measures]]"]
review: draft
---

Train convolutional networks on [[CIFAR-10]] and [[SVHN]] with [[Stochastic gradient descent with momentum|momentum SGD]], without [[No explicit regularization|explicit regularization]], until the average [[Cross-entropy loss|cross-entropy]] on the training set reaches $0.01$. Vary the learning rate, the width, the depth, the dataset and the training-set size; a model is one run at one setting and one random seed. An environment is a pair of settings that differ in one hyperparameter, and the runs of the two settings are compared in pairs within it. The source's sign-error of a [[Generalization measure|generalization measure]] in an environment is the fraction of pairs on which the measure orders the two runs in the opposite direction to the [[Generalization gap (definition)|generalization gap]], weighted by a bounded function of the estimated difference in the gap (Eq. 6) and with the pairs whose difference is below the Monte Carlo noise discarded. It is $0$ when the measure always orders the two runs as the gap does and $1$ when it always orders them the other way. The robust sign-error of the measure is its maximum over the environments.

The source reports that for every one of the 24 measures it evaluates, over 1,600,000 paired comparisons, there is at least one environment in which the sign-error is $1$: in that environment the measure always predicts the wrong direction of the change in generalization. Some measures have a low sign-error on 90% of environments, but none has a low maximum.

```quote
As illustrated in the ‘All’ row, for every one of the 24 measures, there is at least one environment in which the measure always incorrectly predicts the direction of change in generalization. Nonetheless, some measures have low robust error over large fractions of environments, as reflected by the 90th percentiles of the sign-error distributions.
```

## Method

The pairs are drawn from a grid of five hyperparameters: learning rate in $\{10^{-3}, 10^{-2.8}, 10^{-2.5}, 10^{-2.2}, 10^{-2}\}$, depth in $\{2, 3, 4, 5, 6\}$ blocks of three convolutional layers each, width in $\{8, 10, 12, 14, 16\} \times 25$ filters, dataset in $\{$CIFAR-10, SVHN$\}$, and training-set size in $\{50\,000, 25\,000, 12\,500, 6\,250\}$. Ten runs with different seeds are made at each of the 1,000 settings, and 300 runs that failed to meet the cross-entropy criterion as well as an additional criterion of above 99% training accuracy are discarded (Appendix C.1 to C.5). The models are fully convolutional Network-in-Network models, the optimizer is SGD with momentum $0.9$, there is no learning-rate decay, no weight decay and no data augmentation, and the stopping criterion is a training cross-entropy of $0.01$ computed over the whole training set (Appendix C.4 and C.5).

Each environment contributes 100 pairs of runs, and a pair is weighted by the difference in generalization gap, with pairs whose difference is below the Monte Carlo noise level discarded (Section 5 and Appendix A). A measure's sign-error is then its weighted empirical sign-error (Eq. 8). The source evaluates the 24 measures of Appendix C.6 and reports them in Figure 1, with the maximum, 90th percentile and mean over the environments.

## Remarks

- The maximum of the sign-error is a worst case over the environments the grid produces, not over all possible environments; the source says as much in its discussion of distributional robustness (Sections 3 and 7).
- The source reports that the filtering of Monte Carlo noise changes the mean sign-error materially and leaves the maximum roughly unchanged (Appendix A.3).
- The source reports that when the analysis is restricted to SVHN, some measures become perfectly robust on the depth environments, while all still have a maximum of $1$ over all environments (Appendix D.1).
- The source does not claim a causal relationship between a measure and the gap (Section 2 and Appendix E).
- The initialization is not reported by the source; its full specification is in the accompanying code, which this note does not read.