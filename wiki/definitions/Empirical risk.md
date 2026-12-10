---
type: definition
kind: quantity
summary: The average loss of a function on the training sample, the quantity that empirical risk minimization makes small.
source: "[[vonluxburg2008statistical]]"
locator: "Section 2.3, Generalization and consistency"
review: draft
---

The **empirical risk** of a function $f$ on a training sample $S$ of $n$ examples is its average [[Loss function|loss]] on the sample:

$$\hat R(f) = \frac{1}{n} \sum_{i=1}^{n} \ell(f(x_i), y_i).$$

It is also called the training error. Unlike the [[Population risk|population risk]], it can be computed from the [[Supervised learning problem|training sample]] alone.

```quote
Even though we cannot compute the true underlying risk $R(f_{n})$ of this classifier, what we can do is to “count” the number of mistakes on the training points. The resulting quantity also has a name, it is called the empirical risk or the training error. Formally, for any function $f$ it is defined as
```

## Remarks

- The source writes the empirical risk as `R_{\mathrm{emp}}`; here it is $\hat R$, the hat marking a quantity computed from the training sample.
- The empirical risk is an average of $n$ independent copies of the loss, since the examples are drawn independently. That is what makes it an estimator of the population risk for a fixed function; it does not by itself make it a good estimate for a function chosen from the sample.
- With the 0--1 loss the empirical risk is the fraction of training examples that $f$ classifies wrongly, and with the squared loss it is the mean squared residual.
- The empirical risk is a quantity, not a part of the setup, so this note has no `axis`. The rule that chooses a function by minimizing it is the [[Empirical risk minimization|empirical risk minimization]] procedure.
