---
type: definition
kind: procedure
summary: Stochastic gradient descent whose sampling distribution favours examples of low difficulty at first and tends to the training distribution on a schedule.
axis: algorithm
source: "[[weinshall2018curriculum]]"
locator: "Section 2.1, Definition 2"
review: draft
---

**Stochastic curriculum learning** is a variation on stochastic gradient descent in which the learner is exposed to the training examples gradually, according to a difficulty score: at the beginning of training the sampling distribution favours examples with a low difficulty score, and the bias is reduced on a schedule until the examples are sampled from the training distribution as in ordinary SGD. The procedure leaves two choices to its user: how to score the examples, and how to schedule the change in the sampling distribution.

```quote
SCL is a variation on Stochastic Gradient Descent (SGD), where the learner is exposed to the data gradually based on the difficulty score of the training points. [...] In SCL, the sampling is biased to favor easier examples at the beginning of the training. This bias is decreased following some scheduling procedure. At the end of training, points are sampled according to [...] as in vanilla SGD.
```

## Remarks

- The paper's definition leaves the difficulty score unspecified. A curriculum can use the [[Ideal difficulty score]], the loss of the optimal hypothesis, or a practical estimate of it, such as the margin of a classifier trained on a transferred representation (Section 3.1).
- The schedule can be fixed, with steps of a chosen length, or adaptive, with the length of a step set by the current training loss (Section 3.1).
- The definition is a procedure, not a condition on the data or the model: a result that compares curricula states which score and which schedule it uses.
