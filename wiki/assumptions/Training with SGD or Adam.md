---
type: assumption
summary: The optimizer is either stochastic gradient descent or Adam, each run using one of the two.
axis: algorithm
source: "[[weinshall2018curriculum]]"
locator: "Section 3.2, Experimental setup"
review: draft
---

The optimizer is either [[Stochastic gradient descent (definition)|stochastic gradient descent]] or Adam. Each run uses one of the two, not a mixture.

```quote
During training, we applied dropout and $l2$ regularization on the weights, and used either SGD or ADAM to optimize the cross-entropy loss.
```

## Remarks

- The source also applies dropout and an L2 penalty on the weights. The result that names this condition states them in its text, and names the L2 penalty as a separate condition on the objective.
- The source does not fix the learning rate or the batch size in the sentence above. Section 3.2 reports a slow learning rate with Adam for the large network and a faster learning rate with SGD for the comparison across tasks, without giving either value.
- The condition is a disjunction, so it does not imply either optimizer alone. It is the setup of an observation, where the runs with each optimizer are separate setups.
