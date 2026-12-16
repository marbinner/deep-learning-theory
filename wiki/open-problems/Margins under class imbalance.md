---
type: open-problem
summary: "Which statistic of the classwise margin distributions predicts the error on the rarest classes across changes in their frequency?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Across changes in the training frequencies of the classes, with the class-conditional input distributions held fixed, which scalar statistic of the classwise margin distributions predicts the test error on the rarest classes?

## The question

No paper opened here states this question as a conjecture, so there is no conjecture note to show and the question is stated in words. The question asks for a statistic of the [[Classwise margin distribution]] of each class — its minimum, a quantile, its mean, its variance, the full cumulative distribution, or a classwise feature spread — and for a statement that this statistic predicts the error on the rarest classes as their training frequency changes.

A precise statement is missing in three places. First, "predicts" is not fixed: it could mean an upper bound on the classwise error, a monotone ordering of errors across classes, or a calibrated numerical prediction on held-out data. Second, the family of frequency changes is not fixed: [[wang2022margin]] reports CIFAR-LT results at imbalance ratios 100 and 200, [[jitkrittum2022elm]] evaluates long-tailed benchmarks at a fixed imbalance ratio, [[zhu2026reducing]] assumes a balanced training set, and [[cao2019learning]] assumes the class-conditional distributions are unchanged between training and test while evaluating a balanced test distribution. Third, "rarest classes" could mean the single smallest class, a group of tail classes, or the worst-performing class; the balanced test error of [[cao2019learning]] weights every class equally, while [[wang2022margin]] sorts classes by training count and [[jitkrittum2022elm]] groups classes into head, torso and tail by sample-count thresholds.

## What is known

The partial results bear on the question from three sides: classwise margin bounds that explicitly contain the class sample count, a classwise margin bound driven by feature variability, and empirical observations of margin distributions on long-tailed benchmarks.

**Margin bounds that contain the class sample count.** [[cao2019learning]] prove a balanced-error bound in which each class contributes the empirical fraction of its examples with margin at most a class threshold, a Rademacher term divided by that threshold, and a term of order one over the square root of its sample count.

![[Classwise margin bound for imbalanced classification]]

For two classes with a fixed total margin budget, shifting the bias to optimize this bound gives a margin proportional to the inverse fourth root of the class sample count.

![[Optimal class margins scale inversely with the fourth root of class sample counts]]

[[cortes2025balancing]] extend the classwise margin analysis to multi-class confidence margins: the complexity term contains the square root of the sum over classes of the class sample count divided by the squared class confidence margin, and the margins are chosen by cross-validation rather than set by a closed-form distributional statistic.

![[Class-sensitive margin bound with per-class confidence margins]]

**A classwise bound driven by feature variability.** [[zhu2026reducing]] bound the zero-one risk of a linear scorer under class-balanced training by an empirical cross-entropy risk term plus a sum over classes of feature variability divided by squared class margin. With a fixed average margin, the complexity term is minimized by margins proportional to feature variability to the one-third power, so a class with larger feature spread receives a larger margin.

![[Feature variability sets the classwise margin in a generalization bound]]

This result is stated for class-balanced data and tested on class-balanced benchmarks; its appendix says the main experiments omit class-imbalanced evaluation to separate imbalanced class numbers from imbalanced feature spreads, and reports an experiment combining MR2 with logit adjustment on CIFAR-100-IB-100.

**Empirical observations on long-tailed benchmarks.** On long-tailed visual recognition benchmarks trained with standard cross-entropy, [[wang2022margin]] report that the average class margin and average logit decrease from the most frequent head class to the rarest tail class.

![[Average class margins and logits decrease with class frequency]]

The same paper reports that calibrating the classwise margins after standard training improves tail-class accuracy on CIFAR-100-LT.

![[Classwise margin calibration improves tail-class accuracy]]

[[jitkrittum2022elm]] plot the cumulative margin distributions of individual classes on CIFAR100-LT and report that logit adjustment shifts the tail-class margin distribution favourably while ELM (logit margins plus an embedding pull regularizer) reduces the variance of the classwise margin distributions.

![[Embedding margins shift tail-class margin distributions and reduce their variance]]

The bounds of [[cao2019learning]] and [[cortes2025balancing]] are stated in terms of a chosen class margin threshold and the class sample count; [[zhu2026reducing]] states its bound in terms of per-class feature variability under balanced training; and [[wang2022margin]] and [[jitkrittum2022elm]] report average margins, calibration gains and margin CDFs on long-tailed benchmarks.

## What a solution would have to show

A solution would have to state and support one of the following.

- **A bound or ordering.** For a named statistic of the classwise margin distribution, prove an upper bound on the error of the rarest classes, or a monotone relation between that statistic and the error, that holds as the training class frequencies change while the class-conditional input distributions are held fixed. The bound should say how the statistic and the frequency enter, as the bounds of [[cao2019learning]] and [[cortes2025balancing]] do for a margin threshold and sample count, and should not require the statistic to be the threshold that was optimized. It should also cover more than the binary separable case of [[Optimal class margins scale inversely with the fourth root of class sample counts]], and should separate the effect of frequency from the feature variability statistic of [[Feature variability sets the classwise margin in a generalization bound]], which is stated for balanced classes.
- **A controlled frequency sweep.** Holding the class-conditional input distributions fixed, vary the training frequency of the classes and measure the classwise margin distributions and the test error of the rarest classes. Fit or compare candidate statistics — minimum, mean, variance, quantiles of the cumulative distribution, or feature spread — on some frequencies and test whether they predict the rarest-class error at new frequencies. The empirical observations of [[wang2022margin]] and the margin CDF plots of [[jitkrittum2022elm]] motivate such a comparison but do not report it.
- **A negative result.** Show that no statistic of the classwise margin distributions of a stated family can predict the rarest-class error across changes in frequency, for example because classes with the same margin statistic can have different errors once the class-conditional distributions or the frequency changes.

## Approaches tried

- **Label-distribution-aware margins and classwise margin bounds** ([[cao2019learning]], [[cortes2025balancing]]). Derived per-class margin bounds and algorithms; [[cao2019learning]] enforces larger margins for rarer classes, while [[cortes2025balancing]]'s optimal binary confidence margin is larger for the class with more samples when the feature norms are equal, and its multi-class vector scales with class sample count to the one-third power times a feature-norm factor. Stopped at a chosen class margin threshold (or cross-validated confidence margins) and the class sample count, with the optimal margin split proved only for binary separable classification; no statistic of the full margin distribution is tested across frequency changes.
- **Feature-variability margin regularization** ([[zhu2026reducing]]). Derived a class-sensitive bound whose optimal per-class margin is proportional to feature variability to the one-third power and regularized both logit and representation margins. Stopped at class-balanced training in its main analysis and at feature spread, apart from an appendix experiment combining it with logit adjustment on class-imbalanced CIFAR-100-IB-100, without varying class frequency or measuring a margin-distribution statistic.
- **Margin calibration on long-tailed benchmarks** ([[wang2022margin]]). Observed that average margins and logits decrease with class frequency and calibrated per-class margins to improve tail-class accuracy. Stopped at empirical benchmark results and average margins, without a controlled frequency sweep or a full-distribution statistic.
- **Embedding and logit margins with margin CDFs** ([[jitkrittum2022elm]]). Combined logit margins with an embedding pull regularizer and plotted classwise margin cumulative distributions. Stopped at qualitative CDF plots and variance reduction, without testing which statistic predicts rarest-class error across changes in frequency.
