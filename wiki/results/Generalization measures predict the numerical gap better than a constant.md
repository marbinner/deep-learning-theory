---
type: result
summary: In the single-network experiments of the study, many of the 24 measures, after an affine rescaling, predict the numerical generalization gap better in the worst environment than a baseline that fits only a constant.
rigor: empirical
provenance: published
source: "[[dziugaite2020search]]"
locator: "Appendix B, Section B.1 and Figure 5"
assumes: ["[[CIFAR-10]]", "[[SVHN]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]", "[[Stochastic gradient descent with momentum]]", "[[Training stops at a fixed cross-entropy]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Empirical evaluation of generalization measures]]"]
review: draft
---

Take the runs of [[No generalization measure is robust across every hyperparameter change]]: convolutional networks on [[CIFAR-10]] and [[SVHN]], trained by [[Stochastic gradient descent with momentum|momentum SGD]] without [[No explicit regularization|explicit regularization]] to a training [[Cross-entropy loss|cross-entropy]] of $0.01$, at learning rates, widths, depths, datasets and training-set sizes from the grid of the study. A single-network environment is one hyperparameter setting, and the ten runs at it with different seeds are its samples. For a [[Generalization measure|generalization measure]] $\mu$, fit the affine function $\alpha\mu + \beta$ with $\alpha \ge 0$ that minimizes the worst mean squared error over the environments between $\alpha\mu + \beta$ and the [[Generalization gap (definition)|generalization gap]]:

$$\inf_{\alpha \ge 0,\, \beta}\ \sup_{e}\ \mathbb{E}_{\omega \sim P^{e}}\Big[\big(\alpha\,\mu(\omega) + \beta - \operatorname{gap}(\omega)\big)^2\Big],$$

where $e$ ranges over the environments and $\omega$ over the runs of an environment. The source reports that many of the 24 measures, after this transformation, have a lower robust root mean squared error than the baseline with $\alpha = 0$, which fits only a constant and ignores the measure. It also reports that the average mean squared error over the environments is similar across measures while the robust ones differ more.

```quote
Observe that many generalization measures achieve lower robust mean squared error than the baseline oracle. This suggests that these measures do carry meaningful information about generalization error that transfers across all environments.
```

> [!notation]
> - $\alpha$ — the slope of the fitted affine function of the measure.
> - $\beta$ — its intercept.
> - $\omega$ — a run of the experiment: one hyperparameter setting, one random seed and every quantity computed on it.
> - $e$ — an environment: one hyperparameter setting of the grid.
> - $P^{e}$ — the distribution of runs at the setting of environment $e$, over the random seed.

## Method

The environments are the 1,000 settings of the five-hyperparameter grid, each with ten runs of different seeds (Appendix B.1 and C.1). The robust mean squared error is the quantity the source calls the robust MSE of an affine oracle (Eq. 9); the slope is constrained to be non-negative because the measures are meant to upper bound the gap (Appendix B.1). The source compares each fitted measure with the baseline of a bias alone and reports the cumulative distribution of the robust root mean squared error over the 1,000 environments in Figure 5 (Appendix B.1).

## Remarks

- The experiments are reported in the appendix of the source; the main text does not report their numbers.
- The source reports that the measures that do well in this single-network setting also tend to do well in the coupled-network experiments, naming the PAC-Bayes flatness measures and the path norm (Appendix B.1).
- A lower robust mean squared error than a constant says that the measure carries information about the value of the gap in these environments; it does not say that the measure predicts the sign of a change in the gap in every environment, which is what [[No generalization measure is robust across every hyperparameter change]] reports.
- The initialization is not reported by the source.