---
type: definition
kind: property
summary: Every classifier that reaches a given standard accuracy on a task has bounded robust accuracy, so that no classifier on the task is both accurate and robust.
source: "[[tsipras2019robustness]]"
locator: "Theorem 2.1"
review: draft
---

A task has a **trade-off between standard and robust accuracy** when the distribution of inputs and labels is such that every classifier reaching a given standard accuracy has robust accuracy bounded away from one: no classifier on the task is both accurate and robust, and the bound comes from the distribution rather than from a training procedure or a shortage of samples.

> [!notation]
> - $\beta$ — the robust classification error: the probability that the classifier errs on some input within the allowed perturbation of a fresh example.
> - $\beta_{\mathrm{std}}$ — the standard classification error: the probability that the classifier errs on a fresh example without an adversary.

```quote
Any classifier that attains at least $1-\delta$ standard accuracy on $\mathcal{D}$ has robust accuracy at most $\frac{p}{1-p}\delta$ against an $\ell_{\infty}$-bounded adversary with $\varepsilon\geq 2\eta$.
```

## Remarks

- The bound is a straight line through the origin: a classifier that is more accurate without an adversary is less robust, in proportion. The constant is the odds of the correlation probability of the robust coordinate, which the task fixes.
- The trade-off is a different kind of statement from the [[Sample complexity gap of robust classification|sample complexity gap]]: the gap says that robustness costs more samples, the trade-off says that in some tasks it cannot be had at all, however many samples there are. A task can have the gap without the trade-off, as the Gaussian model does.
- The source's theorem is stated for its own distribution with a correlation probability `p` and a feature mean `\eta`, and for an adversary of radius at least twice that mean; this note states the property in general and the result that proves it names the distribution.
