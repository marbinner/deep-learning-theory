---
type: result
summary: On the binary task with one robust and many weakly correlated features, a classifier with a small standard error has robust accuracy at most a constant times that error.
rigor: proved
kind: theorem
provenance: published
source: "[[tsipras2019robustness]]"
locator: "Theorem 2.1"
assumes: ["[[Binary classification with one robust and many non-robust features]]"]
uses: ["[[Robust classification error]]"]
independent-of: [algorithm, architecture, initialization, objective, regime]
shows: ["[[Trade-off between standard and robust accuracy]]"]
quantity: ["[[Robust classification error]]"]
review: draft
---

On the model [[Binary classification with one robust and many non-robust features|with one robust and many non-robust features]], any classifier whose [[Robust classification error|standard classification error]] is $\beta_{\mathrm{std}}$ has robust classification error at least

$$\beta \ge 1 - \frac{q}{1-q}\,\beta_{\mathrm{std}}$$

against an $\ell_\infty$-bounded adversary whose radius is at least $2\mu$. At a correlation probability of $q = 0.95$ the factor is $19$: a standard error of 1% forces a robust error of at least 81%, that is, robust accuracy of at most 19%, and as the standard error tends to zero the robust accuracy falls to zero.

> [!notation]
> - $\beta_{\mathrm{std}}$ — the standard classification error: the probability that the classifier errs on a fresh example without an adversary.

```quote
Any classifier that attains at least $1-\delta$ standard accuracy on $\mathcal{D}$ has robust accuracy at most $\frac{p}{1-p}\delta$ against an $\ell_{\infty}$-bounded adversary with $\varepsilon\geq 2\eta$.

This bound implies that if $p<1$, as standard accuracy approaches $100\%$ ($\delta\to 0$), adversarial accuracy falls to $0\%$.
```

## Proof

In the source, Appendix C. The adversary that subtracts $2\mu y$ from each weakly correlated coordinate maps the distribution of those coordinates under one label onto their distribution under the other, so any information that a classifier takes from them can be turned against it. The proof fixes the classifier's probability of predicting $+1$ given the sign of the robust coordinate and the distribution of the other coordinates, and derives the bound on the robust accuracy from those probabilities.

## Remarks

- The source writes the standard error as `\delta`, the correlation probability as `p` and the feature mean as `\eta`, and it states the theorem for its input in $\mathbb{R}^{d+1}$; this note writes $\beta_{\mathrm{std}}$, $q$ and $\mu$, and its input is in $\mathbb{R}^d$, as in [[Binary classification with one robust and many non-robust features]].
- The bound holds for every classifier, whatever its form and however it was obtained, so it does not depend on the algorithm, the architecture, the initialization, the objective or the number of samples. The source stresses that the trade-off is a property of the distribution and survives the limit of infinite data.
- The theorem is tight: at a standard error of $1-q$ the classifier that uses the robust coordinate alone attains both accuracies $q$, which is the bound.
- The bound is on the accuracy of a classifier with a given standard error, and it is stated here in terms of errors: a standard error $\beta_{\mathrm{std}}$ gives a robust error of at least $1 - \frac{q}{1-q}\beta_{\mathrm{std}}$, so a small standard error forces a large robust error.
- The task has no classifier that is both accurate and robust, so it cannot be fixed by more data. This is the opposite of the situation in [[Robust classification of a Gaussian mixture needs of order the square root of the dimension samples]], where a robust classifier exists and only the number of samples stands in the way.
