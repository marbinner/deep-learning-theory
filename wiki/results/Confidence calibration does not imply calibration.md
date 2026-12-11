---
type: result
summary: For a label space of three classes, a classifier can be confidence calibrated and have every marginal prediction calibrated without being calibrated.
rigor: proved
kind: proposition
provenance: published
source: "[[vaicenavicius2019evaluating]]"
locator: "Example 1, Section 2, and Table 1"
assumes: ["[[Three-class classification]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Calibration]]"]
review: draft
---

A classifier can be [[Confidence calibration|confidence calibrated]] and have every marginal prediction calibrated while failing to be [[Calibration of a probabilistic classifier|calibrated]], for a label space of three classes. The classifier makes the six predictions in the table, each with probability $1/6$, and the true conditional distribution of the label given each prediction is the second column.

| predicted distribution | true conditional distribution |
|---|---|
| $(0.1,\ 0.3,\ 0.6)$ | $(0.2,\ 0.2,\ 0.6)$ |
| $(0.1,\ 0.6,\ 0.3)$ | $(0.0,\ 0.7,\ 0.3)$ |
| $(0.3,\ 0.1,\ 0.6)$ | $(0.2,\ 0.2,\ 0.6)$ |
| $(0.3,\ 0.6,\ 0.1)$ | $(0.4,\ 0.5,\ 0.1)$ |
| $(0.6,\ 0.1,\ 0.3)$ | $(0.7,\ 0.0,\ 0.3)$ |
| $(0.6,\ 0.3,\ 0.1)$ | $(0.5,\ 0.4,\ 0.1)$ |

Every row has a largest entry of $0.6$, in one of the three positions; the classifier is not calibrated because the prediction $(0.1, 0.6, 0.3)$ is followed by class $1$ with probability $0$, and not with probability $0.1$.

```quote
Let us take a look at a simple example in which perfect calibration according to Guo et al. (2017) and calibrated marginal predictions do not imply reliability. Suppose $𝒴 = \{1, 2, 3\}$. Let $𝑔$ be a probabilistic classifier that predicts the six probability distributions in the first column of Table 1 with equal probability and assume that the true conditional distribution $ℙ[𝑌 ∈ ⋅ | 𝑔(𝑋)]$ is given by the second column. [...] The model is perfectly calibrated according to Guo et al. (2017) and additionally all marginal predictions are calibrated. However, $𝑔$ is not reliable since (1) is not satisfied.
```

## Proof

The example is a finite check of the three conditions against the table; the predictions are equally likely, so each condition is an average over the six rows.

**Confidence calibration.** Every prediction has maximum $0.6$, so the confidence is $0.6$ on every input. The true probability of the predicted class is $0.6, 0.7, 0.6, 0.5, 0.7, 0.5$ in the six rows, whose mean is $0.6$. Hence $\mathbb{P}(\hat Y = Y \mid \hat P = 0.6) = 0.6$.

**Marginal calibration.** For each class, group the rows by the probability that the classifier gives it. For class $1$ the predicted probabilities are $0.1, 0.1, 0.3, 0.3, 0.6, 0.6$ and the true probabilities are $0.2, 0.0, 0.2, 0.4, 0.7, 0.5$; the mean true probability in each group is $0.1$, $0.3$ and $0.6$, the value of the group. For class $2$ the same grouping gives the means $0.1$, $0.3$ and $0.6$, and for class $3$ they are $0.1$, $0.3$ and $0.6$.

**Failure of calibration.** The prediction $(0.1, 0.6, 0.3)$ occurs with probability $1/6$, and given it the probability of class $1$ is $0$, not $0.1$. So the calibration function at that prediction differs from the prediction, and the classifier is not calibrated.

## Remarks

- The example shows that confidence calibration and marginal calibration are strictly weaker than calibration of the whole distribution, and that the difference already appears with three classes; for two classes the three conditions coincide.
- The source uses it to argue that a classifier evaluated only by the confidence of its predicted class can be wrong about the rest of its distribution, which matters when a decision depends on a class other than the predicted one.
- It is a statement about definitions and says nothing about any trained network.
