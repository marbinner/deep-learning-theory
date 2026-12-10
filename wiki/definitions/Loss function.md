---
type: definition
kind: object
summary: The cost of one prediction, a function of the predicted value and the label, zero when the two agree.
axis: [objective]
source: "[[vonluxburg2008statistical]]"
locator: "Section 2.2, The formal setup"
review: draft
---

A **loss function** $\ell$ assigns to a prediction $\hat y$ and a label $y$ the cost $\ell(\hat y, y)$ of predicting $\hat y$ when the true label is $y$. A loss of zero means a perfect prediction, and a larger value a worse one. The loss of a function $f$ on an example $(x, y)$ is $\ell(f(x), y)$.

```quote
To this end, we introduce a loss function. This is a function $\ell$ which tells us the “cost” of classifying instance $X\in\mathcal{X}$ as $Y\in\mathcal{Y}$. For example, the simplest loss function in classification is the 0-1-loss or misclassification error: the loss of classifying $X$ by label $f(X)$ is 0 if $f(X)$ is the correct label for $X$, and 1 otherwise: [...] In regression, where the output variables $Y$ take values that are real numbers rather than class labels, a well-known loss function is the squared error loss function $\ell(X,Y,f(X))=(Y-f(X))^{2}$. The general convention is that a loss of $0$ denotes perfect classification, and higher loss values represent worse classification performance.
```

## Remarks

- The source writes the loss of an example as `\ell(X,Y,f(X))`, a function of the input, the label and the prediction. Here it is $\ell(\hat y, y)$, a function of the prediction and the label, the form the wiki's notation fixes; the input has no role beyond producing the prediction.
- The 0--1 loss of classification and the [[Squared loss]] of regression are the two examples the source gives; the wiki also has the [[Cross-entropy loss]], the [[Hinge loss]], the [[Logistic loss]] and the [[Exponential loss]].
- The loss is what a condition on the `objective` part of the setup fixes. A statement that holds for every loss says so by naming no condition there; one that needs a particular loss, or a property of it such as boundedness, names that condition in `assumes`.
