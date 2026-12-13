---
type: definition
kind: quantity
summary: The expected loss of a function on a new example drawn from the data distribution, the quantity that supervised learning aims to make small.
source: "[[vonluxburg2008statistical]]"
locator: "Section 2.2, The formal setup"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **population risk** of a function $f$ is its expected [[Loss function|loss]] on an example drawn from the distribution $\mathcal{D}$ of the [[Supervised learning problem|supervised learning problem]]:

$$R(f) = \mathbb{E}_{(x,y) \sim \mathcal{D}}\left[ \ell(f(x), y) \right].$$

It is the average loss over all examples, not over the training sample; the average over the sample is the empirical risk.

```quote
While the loss function measures the error of a function on some individual data point, the risk of a function is the average loss over data points generated according to the underlying distribution $P$, [...] That is, the risk of a classifier $f$ is the expected loss of the function $f$ at all points $X\in\mathcal{X}$.
```

## Remarks

- The source writes the distribution as `P`; here it is $\mathcal{D}$, and the expectation is written over the draw of the example from it. The source's risk is the expected loss of a classifier; the definition is the same for a function that is not a classifier.
- The risk cannot be computed without knowing $\mathcal{D}$, which the learner does not. The survey makes this the starting point: since the risk cannot be computed, the theory has to relate it to the sample.
- With the 0--1 loss the risk is the probability that the function predicts the wrong label; with the squared loss it is the mean squared error. The risk of a function is a quantity, not a part of the setup, so this note has no `axis`.
- The best function in a class is the one with the smallest risk, which the source assumes to be unique (Equation 3); the Bayes classifier is called "the best classifier which exists at all", and the source does not state that it attains the smallest risk over all functions.
