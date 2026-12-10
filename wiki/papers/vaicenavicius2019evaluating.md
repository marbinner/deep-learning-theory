---
type: paper
title: "Evaluating model calibration in classification"
authors: [Juozas Vaicenavicius, David Widmann, Carl Andersson, Fredrik Lindsten, Jacob Roll, Thomas B. Schön]
year: 2019
venue: "Proceedings of the 22nd International Conference on Artificial Intelligence and Statistics (AISTATS 2019), PMLR 89:3459–3467"
arxiv: "1902.06977"
summary: Formalises calibration of a probabilistic classifier through its calibration function, shows that the binned estimate of miscalibration is biased low, and proposes consistency resampling for testing it.
review: draft
---

## What it shows

- **Calibration of the whole predictive distribution** (Section 2, Eq. (1)): a probabilistic classifier `g` is reliable, or calibrated, when the conditional distribution of the label given the prediction is the prediction itself, written `P[Y ∈ · | g(X)] = g(X)`. The confidence calibration of Guo et al. is the weaker condition that the probability of the predicted class, given the confidence, equals the confidence.
- **Calibration functions and measures** (Section 3): the calibration function `r(μ) = P[Y ∈ · | g(X) = μ]` carries all the calibration information, and a classifier is calibrated exactly when it is the identity; a distance on the simplex turns its deviation from the identity into the expected miscalibration, the expectation of the distance between the prediction and the calibration function at that prediction.
- **Many calibrated classifiers** (Proposition 1, Section 3): for any measurable function `h`, the map that sends an input to the conditional distribution of the label given `h(X)` is calibrated, so calibration alone does not pin down the classifier; if `h` is a bijection this map is the Bayes classifier, and if `h` is constant it always predicts the marginal distribution of the label.
- **Confidence calibration is weaker than reliability** (Example 1, Section 2): for a label space of three classes, a classifier can be perfectly calibrated in the sense of Guo et al. and have every marginal prediction calibrated while failing the full condition; the paper gives six predicted distributions with equal probability whose true conditional distributions differ from them.
- **The binned estimate is a lower bound** (Theorem 2, Section 4.1): for a continuous convex distance and a fixed, data-independent partition, the binned estimator of the expected miscalibration converges almost surely to a limit at most the expected miscalibration, with equality only when the distance is affine on the set where the difference between the calibration function and the prediction lives in each cell. The paper reads this as the estimator being asymptotically inconsistent with a negative bias when the number of bins is fixed and the sample grows.
- **The estimates and the diagrams can disagree** (Section 5.2): on CIFAR-10 the binned estimates of miscalibration can be lower for ResNet and DenseNet than for LeNet, while the reliability diagrams are consistent with calibration for LeNet and do not seem to support it for the two deeper networks to the same extent.
- **Consistency resampling** (Section 4.2 and Section 4.3): the distribution of the estimator under the hypothesis that the model is calibrated can be simulated by resampling labels from the predictions, which yields consistency bars for reliability diagrams and a p-value for a test of perfect calibration.

## Limits

- The lower-bound result of Theorem 2 is asymptotic in the number of samples at a fixed partition; the paper says that rates for the bias and variance of binning schemes are left to future work (Section 4.3).
- The paper states that comparing two models by the realised values of their miscalibration estimates alone is unjustified, since the estimators are random variables with different distributions and possibly different biases (Section 4.3).
- The framework is for classification; the paper's experiments are on standard image classifiers.
