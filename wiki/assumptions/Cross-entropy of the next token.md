---
type: assumption
summary: The loss is the cross-entropy of the next token given the model's scores, the negative log of the probability that the softmax over the vocabulary gives the token that follows.
axis: objective
source: "[[tian2023scan]]"
locator: "Section 3, Objective and Eq. (2)"
review: draft
---

The training objective is the cross-entropy loss of next-token prediction: for a sequence whose next token is $y$, the loss is the negative logarithm of the probability that the softmax of the model's scores assigns to $y$, and the model maximises the expected log-likelihood of the next token over the data distribution.

```quote
Objective. We maximize the likelihood of predicted $(T+1)$-th token using cross entropy loss:
```

## Remarks

- The source writes the objective as a maximisation of a log-likelihood; it is the same loss as the [[cross-entropy loss]] of classification, with the vocabulary as the set of classes.
- The setting names no explicit penalty; the source does not add one to the objective of its analysis.