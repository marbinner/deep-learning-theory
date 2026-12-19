---
type: paper
title: "Conformal Prediction: A Gentle Introduction"
authors: [Anastasios Nikolas Angelopoulos, Stephen Bates]
year: 2023
venue: "Foundations and Trends in Machine Learning 16(4), pp. 494-591"
arxiv: "2107.07511"
doi: 10.1561/2200000101
summary: "A tutorial on split and full conformal prediction: how to turn any point predictor into prediction sets with a finite-sample marginal coverage guarantee, and extensions to class-conditional coverage, risk control and covariate shift."
review: draft
---

## What it shows

- Section 1, Theorem 1: the split conformal procedure, with calibration examples and a test example from the same i.i.d. sequence, gives prediction sets that contain the true label with probability at least $1-\alpha$, where $n$ is the number of calibration examples; the guarantee holds for any score function and any distribution. The upper bound $1-\alpha + \frac{1}{n+1}$ is Theorem D.2 of Appendix D, under a continuous joint distribution of the scores.
- Section 3.2: the coverage of a split conformal set, over the draw of the calibration set, follows a Beta distribution with parameters $n+1-l$ and $l$ when the threshold is the $l$-th largest calibration score; this is what makes the guarantee finite-sample rather than asymptotic.
- Section 4.2, Proposition 2: under i.i.d. data, calibrating the score within each class gives coverage at least $1-\alpha$ within every class.
- Section 4.3, Theorem 2: conformal risk control, which calibrates a parameter so that the expected loss is at most $\alpha$, under the assumption that the loss is monotone in the parameter for every example.
- Section 4.5, Theorem 3: weighted conformal prediction, which restores marginal coverage when the test distribution differs from the calibration distribution, with weights the ratio of the two densities.
- Appendix D: the proof of the coverage guarantee, which reduces it to the exchangeability of the calibration scores and the test score, and the upper bound $\mathbb{P}[Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}})] \le 1-\alpha + \frac{1}{n+1}$.

> [!notation]
> - $\alpha$ — the miscoverage level: one minus the coverage the procedure promises.
> - $\mathcal{C}(x)$ — the prediction set returned for an input $x$.
> - $Y_{\mathrm{test}}$, $X_{\mathrm{test}}$ — the label and the input of the test example.

## Limits

- The basic guarantee is marginal: it holds on average over the test inputs, and Section 3.1 states that conditional coverage, coverage for every input, is impossible to achieve in the most general case.
- The coverage guarantee assumes the calibration and test examples come from the same distribution; covariate shift needs the weighted version of Section 4.5.
- The risk control of Section 4.3 assumes the loss is monotone in the parameter being calibrated.