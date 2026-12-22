---
type: assumption
summary: "The number of gradient steps, on the same data or on batches of it, is a constant while the sample size and the dimension go to infinity."
axis: regime
source: "[[montanari2026phase]]"
locator: "Sections 1.1.2 and 2.3"
review: draft
---

The number of gradient steps is chosen first and stays fixed. The number of examples and the input dimension go to infinity afterwards.

```quote
Our first result establishes that hard directions are not learned within $O(1)$ steps of gradient descent.
[...]
We use an exact characterization of gradient descent in the limit of $n,d\to\infty$, for any constant number of iterations $t$,
```

## Remarks

- A bound that holds under this condition may have constants that grow with the number of steps. It then says nothing about a number of steps that grows with the dimension, even as slowly as $\log d$.
- The learning rate that goes with it is of order one when the data matrix is normalized so that one step changes each prediction by an amount of order one.
