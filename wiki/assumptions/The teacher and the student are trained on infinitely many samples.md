---
type: assumption
summary: The teacher and the student are trained on infinitely many samples, so the analysis is carried out entirely in function space rather than from a finite sample.
axis: regime
source: "[[busbridge2025distillationlaws]]"
locator: "Appendix C.1.1, the paragraph after Equations (14)-(15)"
review: draft
---

The teacher and the student are exposed to an infinite amount of training data, so the analysis is carried out entirely in function space: the fits are the norm-constrained least-squares minimisers over the hypothesis spaces, and no finite-sample error enters.

```quote
Note that we assume the teacher and student are exposed to an infinite amount of training data, hence our analysis is carried over entirely in function space.
```

## Remarks

- The source states the condition inside the setup of the kernel-regression proof of the capacity gap, in the paragraph after the two constrained optimisations, and not as a numbered assumption.
- It is what separates this result from the empirical language-model runs of the same paper: there the student is trained on a finite number of tokens, so the finite-sample behaviour is part of what the runs measure; here it is excluded by assumption.
- This is a stronger condition than [[The dataset is effectively infinite]], which allows a training set that is large enough that the number of examples does not limit the loss; here the sample size is infinite, and the fits are the population-level minimisers.