---
type: assumption
summary: The training data are drawn from the whole input distribution rather than from a finite sample of it, so that the loss the parameters minimize is the expected loss.
axis: regime
source: "[[sabbaghi2024]]"
locator: "Section 5"
review: draft
---

The training data are not a finite sample: the source calls this the population regime, having access to infinite amounts of data, and proves its statements about the minimizer of the expected loss rather than of an empirical one.

```quote
We show that in the population regime, i.e., having access to infinite amounts of data, when the transformer is trained by gradient descent (with weight decay), encoding these symmetries into the structure of the positional vectors through RPE will provably lead to length generalization on the unseen positions.
```

## Remarks

- The source states the condition for one theorem and for no other part of the paper: its experiments draw a finite training set. A result under this condition says nothing about a model trained on a finite sample.
- The condition is on the amount of data, not on its distribution: the source's task draws its inputs from a fixed distribution at every position, and this note does not say which.