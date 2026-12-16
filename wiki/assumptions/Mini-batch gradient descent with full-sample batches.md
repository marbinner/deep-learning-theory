---
type: assumption
summary: "Mini-batch gradient descent updates only the hidden weights, using batches of size of order the sample size, a stated step size, and a constant number of iterations."
axis: algorithm
source: "[[shah2020pitfalls]]"
locator: "Theorem 1"
review: draft
---

The optimizer is mini-batch gradient descent over the hidden weights $w$, with batch size $\Theta(n)$ where $n$ is the number of training examples, step size $\eta=\Omega((\log d)^{-1/2})$, run for $O(1)$ iterations. The output weights are held fixed.

```quote
after $O(1)$ iterations, mini-batch gradient descent (over $w$) with hinge loss, step size $\eta=\Omega{{(\log d)^{\nicefrac{{\scalebox{0.75}[1.0]{$-$}1}}{{2}}}}}$, mini-batch size $\Theta(m)$
```

## Remarks

This is the first-order hidden-weight part of the algorithm in Theorem 1; the loss is [[Linear hinge loss]] and the sample and dimension sizes are a separate condition.
