---
type: assumption
aliases: [Two-parameter model with one training point]
summary: The two-parameter model of the source is fitted by least squares to a single training point, so that its global minima form the hyperbola $ab = y/x$.
axis: data
source: "[[barrett2021implicit]]"
locator: "Section 5"
review: draft
---

The model has two parameters, written `a` and `b` as in the source, predicts `abx` for an input $x$, and is fitted by the squared loss to a single training point $(x, y)$ with $x \ne 0$: the loss is `(y - abx)^2 / 2`, which the source writes as `E(a, b)`. Its global minima are the points of the hyperbola `ab = y/x`.

```quote
In our first experiment we explore implicit and explicit gradient regularization in a simple two-parameter model with a loss given by $E(a,b)=\left(y-f(x;a,b)\right)^{2}/2$, where $f(x;a,b)=abx$ is our model, $a,b\in\mathbb{R}$ are the model parameters and $x,y\in\mathbb{R}$ is the training data. [...] For a single data point, this model is overparameterized with global minima located along a curve attractor defined by the hyperbola $ab=y/x$.
```

## Remarks

- The source picks the model because a two-dimensional parameter space lets the whole trajectory of [[Gradient descent (definition)|gradient descent]] be drawn, and the minima form a curve attractor that the trajectories approach.
- With one training point the fit is exact at every point of the hyperbola, so the model has no generalization question of its own; the source measures test error on a second point (Appendix A.4, Figure A.2).
- The training point of the source's experiment is $(x, y) = (1, 0.6)$ (Table A.1 of the source); the test point, on which the source measures test error, is $(0.5, 3/5)$ (the caption of Figure A.2 of the source).