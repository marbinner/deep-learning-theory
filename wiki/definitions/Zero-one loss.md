---
type: definition
kind: object
summary: "The loss that counts one error: one on every example whose prediction differs from the label, and zero on every example it gets right."
axis: objective
source: "[[vonluxburg2008statistical]]"
locator: "Section 2.2, The formal setup"
review: draft
---

The **0--1 loss** of a prediction $\hat y$ against a label $y$ is

$$\ell(\hat y, y) = \mathbf{1}\{\hat y \neq y\} ,$$

one on every example the prediction gets wrong and zero on every example it gets right. With it the [[Population risk|risk]] of a classifier is the expected loss, which the survey glosses as counting the misclassified elements of the instance space (Section 2.2), that is the probability of a wrong label, and the [[Empirical risk|empirical risk]] is the fraction of training examples misclassified.

```quote
For example, the simplest loss function in classification is the 0-1-loss or misclassification error: the loss of classifying $X$ by label $f(X)$ is 0 if $f(X)$ is the correct label for $X$, and 1 otherwise [...] The general convention is that a loss of $0$ denotes perfect classification, and higher loss values represent worse classification performance.
```

## Remarks

- The source writes the loss of an example as a function of the input, the label and the prediction; here it is $\ell(\hat y, y)$, the form the wiki's notation fixes. The source calls it the 0-1-loss or the misclassification error.
- The 0--1 loss takes values in $[0, 1]$, so [[Bounded loss on one example]] holds with the bound set to one; it is the loss the uniform convergence bound and the consistency results of [[vonluxburg2008statistical]] are stated for.
- The survey defines the 0--1 loss through its case distinction and says nothing about convexity or about training with a surrogate; the fact that practice trains with a convex surrogate such as the [[Cross-entropy loss]] or the [[Hinge loss]] comes from elsewhere and is not a statement of this source.
