---
type: assumption
summary: The parameters of the network start from independent draws from the uniform distribution on the unit cube, one for each of several independent runs.
axis: initialization
source: "[[choromanska2015loss]]"
locator: "Section 5.1, \"Neural Network\""
review: draft
---

Every run of training starts from its own parameter vector, whose entries are independent draws from the uniform distribution on the interval from $0$ to $1$. Several runs of one network therefore start from unrelated points, and what they find is a sample of the minima that the landscape has, not one basin followed from one initialization.

```quote
we trained 1000 networks with one hidden layer and $n_{1}\in\{25,50,100,250,500\}$ hidden units (in the paper we also refer to the number of hidden units as nhidden), each one starting from a random set of parameters sampled uniformly within the unit cube.
```

## Remarks

- The source writes the number of hidden units `n1` and `nhidden`; this wiki writes the width $m$.
- The condition is a condition on the initialization and not on the data: it says where each run starts, and it is what makes the spread of the losses at the solutions a property of the landscape rather than of one trajectory.
