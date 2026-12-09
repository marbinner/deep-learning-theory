---
type: assumption
summary: The learned model equals the target at as many points, drawn independently from the distribution of the inputs, as the model has parameters.
axis: trajectory
source: "[[bahri2024explaining]]"
locator: "Section 2.2.2 and Theorem 3"
review: draft
---

The learned model equals the target at $p$ points that are drawn independently from the distribution of the inputs, where $p$ is the number of parameters of the model.

```quote
If we construct a sufficiently smooth estimator for $\mathcal{F}$ by interpolating among $P$ randomly chosen points from the (arbitrarily large) training set, then by the argument above the loss will be bounded by $\mathcal{O}(P^{-1/d})$. [...] Further let $f(x)=\mathcal{F}(x)$ for $P$ points sampled i.i.d from $\mathcal{M}_{d}$
```

## Remarks

- The theorem of the source is stated for a number of points. That this number is the number of parameters is the reading of the source: it thinks of the model as a piecewise approximation of the target with about as many regions as parameters, each pinned to the target at one point.
- It is the counterpart of [[interpolation of the training data]] for a model with fewer parameters than training examples, which cannot fit all of them.
