---
type: concept
summary: "Prediction sets that contain the label with a chosen probability for any model, under exchangeability of the data alone."
home: "[[Generalization]]"
prerequisites: ["[[Generalization]]"]
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> Conformal prediction turns any point predictor into a prediction set that contains the true label with a probability the user chooses, in any number of examples and under any distribution of the data, provided the examples are exchangeable.

**Conformal prediction** is a set of ways to report uncertainty alongside a prediction. Instead of one label, a conformal predictor reports the set of labels that are not ruled out by the data, and the set is guaranteed to contain the true label with probability at least $1-\alpha$, whatever the model that produced the prediction and whatever the distribution of the data — the only assumption is that the examples come from an [[Exchangeable examples|exchangeable]] sequence. [[shafer2008tutorial]] set out the method and proved its validity and its optimality; [[angelopoulos2023gentle]] gives the split version that is standard in practice and the extensions to class-conditional coverage, risk control and covariate shift; [[lei2018distribution]] works out the method for regression, with bands rather than label sets, and proves that the band approaches the oracle band under stability. The guarantee is distribution-free and finite-sample: the sets are valid without distributional assumptions or model assumptions, which is what the sources recommend them for in high-risk settings such as medical diagnostics.

No figure of this wiki computes a conformal prediction set, so the page shows none.

> [!notation]
> - $\alpha$ — the miscoverage level: one minus the coverage the prediction set promises, as in [[Split conformal prediction]]. The nonconformity of the $i$-th example is written $\alpha_i$ in [[Conformal p-value]].
> - $\varepsilon$ — the error level: the probability the true label falls outside the prediction region, as in [[Conformal p-value]] and [[Conformal prediction regions are valid under exchangeability]]. The coverage slack and the failure probability of [[The coverage of split conformal prediction, conditionally on the calibration set, is Beta distributed]] are written $\varepsilon$ and $\delta$ there.
> - $\delta$ — a confidence level, the error level at which the region predictor $\gamma$ asserts a region in [[The conformal algorithm is optimal among invariant valid nested region predictors]]; the failure probability in [[The coverage of split conformal prediction, conditionally on the calibration set, is Beta distributed]].
> - $Y_{\mathrm{test}}$, $X_{\mathrm{test}}$ — the label and the input of the test example, as in [[Split conformal prediction]]. The event that the prediction set contains the true label is written $Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}})$ in [[Marginal coverage]].

## Intuition

The method rests on one observation: under exchangeability the candidate's score is equally likely to come out equal to any of the $n$ scores in the bag, so the probability that it is among the largest a fraction $\varepsilon$ of them is at most $\varepsilon$. Conformal prediction turns this into a prediction rule. A [[Nonconformity score|score]] measures how badly a candidate label disagrees with the input; the conformal p-value of a candidate is the fraction of the held-out examples that are at least as nonconforming as the candidate is ([[Conformal p-value]]). The prediction set is the set of candidates whose score is not among the most extreme a fraction of them: the p-value of [[Conformal p-value]] in the exchangeability version, the quantile threshold $\hat q$ of [[Split conformal prediction]] in the split version.

Two versions of the same idea. In full conformal prediction the held-out examples are the training examples themselves, and the score is recomputed for every candidate label, retraining the model each time; in split conformal prediction a separate calibration set supplies the scores once, and the model is trained on the rest. The split version is the one practice uses, because it fits the model one time, while the full version fits the model $(n+1)$ times for each candidate label.

## The smallest model that shows it

The smallest setting in which the guarantee can be seen exactly is the one in which the scores have a continuous distribution. Take a classification problem with a fixed score function $s$, and let the calibration scores $s_1, \dots, s_n$ and the test score $s_{\mathrm{test}}$ be i.i.d. from a continuous distribution. The split conformal threshold is the $\frac{\lceil (n+1)(1-\alpha) \rceil}{n}$ empirical quantile of the calibration scores, and the test score falls below it with probability at least $1-\alpha$: by exchangeability the test score is equally likely to fall anywhere between the calibration scores, so its probability of falling below the threshold is exactly the fraction of positions the threshold occupies among the $n+1$ scores, which is at least $1-\alpha$. The upper bound of [[Split conformal prediction covers the label with probability at least one minus alpha]] holds under the same continuity condition, and the coverage is at most $1-\alpha + \frac{1}{n+1}$, so the guarantee is almost exact for a large calibration set.

## Formal statement

The statements below are the ones the page shows. Each names its source and where in the source it is found; the conditions each holds under are in its note.

The validity of the method under the weakest assumption it needs, exchangeability:

![[Conformal prediction regions are valid under exchangeability]]

The split conformal procedure, which is what practice uses, and its finite-sample guarantee:

![[Split conformal prediction covers the label with probability at least one minus alpha]]

The guarantee is not only valid; among invariant valid nested region predictors, none gives smaller regions:

![[The conformal algorithm is optimal among invariant valid nested region predictors]]

The guarantee is finite-sample, and the distribution of the coverage says how far the actual coverage is from the promised one for a finite calibration set:

![[The coverage of split conformal prediction, conditionally on the calibration set, is Beta distributed]]

The regression version is the same split procedure with the score the absolute residual of the estimator; [[lei2018distribution]] prove that under i.i.d. data, independent symmetric noise, a stable estimator and a density of the residual bounded away from zero near its $\alpha$ upper quantile the band approaches the oracle band, centred on the estimator and built from the distribution of its residuals, and that under a consistent estimator and the density of the noise bounded away from zero near its $\alpha$ upper quantile it converges to the super oracle band, built with the true regression function and the true error distribution, and so has asymptotic conditional coverage.

## Evidence and limits

The guarantee is distribution-free and finite-sample, but only marginal. It says the prediction set contains the true label on average over the test inputs, not for every input: conditional coverage, $\mathbb{P}( Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}}) \mid X_{\mathrm{test}} ) \geq 1-\alpha$, is impossible to achieve in the most general case, as Section 3.1 of [[angelopoulos2023gentle]] states, and the class-conditional version of Section 4.2 restores it within each class. The guarantee also needs exchangeability: Section 4.5 of [[shafer2008tutorial]] shows on a USPS experiment that when the examples are not exchangeable the regions can miss more often than the promised level.

The size of the set is not controlled by the coverage guarantee. Any score function gives valid coverage, and the choice of it decides how large the set is: a score that ranks the labels well gives a small set, a score that ranks them badly gives a set close to the whole label space, both with the same coverage. The optimality result of [[shafer2008tutorial]] is among region predictors that are invariant, valid and nested; the source notes there are reasons to use a predictor that is not invariant, for instance to exploit departures from exchangeability.

The split version pays for its cheapness in calibration. It holds out $n$ examples from training, so the model is trained on less data, and the guarantee needs $n$ large enough: the Beta distribution of the coverage says that at $\alpha = 0.1$ a coverage slack of $0.1$ needs $n = 22$ calibration examples and a slack of $0.001$ needs $n = 244390$, which is why the source's guideline is about a thousand calibration points. Covariate shift, where the test distribution differs from the calibration distribution, breaks the guarantee; the weighted version of Section 4.5 of [[angelopoulos2023gentle]] restores it with weights the ratio of the two densities.

## Relation to other ideas

Conformal prediction is a distribution-free answer to the question of what a prediction means, and it sits beside the distributional answers of the wiki. The [[Generalization]] hub collects the results that bound the error of a predictor under a distributional assumption; conformal prediction bounds the coverage of a prediction set under no assumption on the distribution at all, only on its symmetry. Its score function plays the role that the [[Nonconformity score]] of the exchangeability story plays: both rank candidates by how badly they agree with the input, and both are thresholded at a quantile of their values on held-out examples.

The risk control of Section 4.3 of [[angelopoulos2023gentle]] applies the same calibration idea to a loss rather than to a label: a parameter is tuned so that the expected loss is at most $\alpha$, under the assumption that the loss is monotone in the parameter for every example.