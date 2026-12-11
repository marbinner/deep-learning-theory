---
type: assumption
summary: The number of hidden units is unbounded, so the infimum over networks ranges over every width.
axis: regime
source: "[[savarese2019infinite]]"
locator: "Abstract and Section 2"
review: draft
---

A network class is taken with **unbounded width**: its number of hidden units is any natural number, and a quantity defined as an infimum over the networks of the class ranges over all of them, however wide. A function then belongs to the class when a network of some finite width represents it exactly, and to the extended class when networks of growing width approach it.

```quote
We consider the question of what functions can be captured by ReLU networks with an unbounded number of units (infinite width), but where the overall network Euclidean norm (sum of squares of all weights in the system, except for an unregularized bias term for each unit) is bounded; or equivalently what is the minimal norm required to approximate a given function.
```

## Remarks

- The condition is about the class, not about a trained network: a result that holds under it is a statement about every width at once, and not about the limit in which one trained network is taken. [[Infinite width at a fixed feature-learning strength]] and [[Large network limit]] are limits of a different kind, in which a network of width $m$ is trained and $m$ grows.
- The number of units is what the representation cost minimizes over, together with the weights: a wider network can represent the same function at no greater cost, and the cost of a function is the infimum over all widths ([[savarese2019infinite]], Section 2).