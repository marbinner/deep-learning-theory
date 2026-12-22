---
type: assumption
summary: "The sample is drawn once. Every step picks one of its examples uniformly at random, with replacement, and moves all weights along the gradient of the loss on it at a constant learning rate."
axis: algorithm
source: "[[tsikouras2026sgd]]"
locator: "Eq. (2), Section 2"
review: draft
---

A sample of $n$ examples is drawn before training and never changes. At every step one index is drawn uniformly from $\{1, \dots, n\}$, independently of everything else, and all weights take a gradient step on the loss of that single example. The learning rate is constant, and there is no penalty.

```quote
At every iteration $n\geq 0$ we draw an index $I_{n}\sim\mathrm{Unif}\{1,\dots,M\}$, independently of everything else, and update both layers simultaneously on that single example [...] Both layers are updated after every sampled example, using a constant learning rate and no explicit regularization.
```

## Remarks

- Examples are used again and again, so the gradient noise at one step is not independent of the weights. [[One-pass SGD]] avoids this by using each example once.
