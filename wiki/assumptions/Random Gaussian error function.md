---
type: assumption
aliases: [A random error function, Random Gaussian error function]
summary: The training objective is drawn at random from a Gaussian ensemble of functions, so that its values at fixed parameter vectors are jointly Gaussian.
axis: objective
source: "[[dauphin2014identifying]]"
locator: "Section 2"
review: draft
---

The training objective $\mathcal{L}$ is not a fixed function but a draw from an ensemble of functions in which the values at any finite set of parameter vectors are jointly Gaussian, with a mean and a covariance that depend only on the parameter vectors and on the dimension $p$ of the parameter space. The ensemble is the one of statistical physics: a random error function on a high-dimensional domain, whose [[Critical point|critical points]] can be counted by the methods reviewed in [[dauphin2014identifying]], Section 2.

```quote
Here we review arguments from disparate literatures suggesting that saddle points, not local minima, provide a fundamental impediment to rapid high dimensional non-convex optimization. One line of evidence comes from statistical physics. Bray and Dean (2007); Fyodorov and Williams (2007) study the nature of critical points of random Gaussian error functions on high dimensional continuous domains using replica theory (see Parisi (2007) for a recent review of this approach).
```

## Remarks

- The source states the ensemble by reference to the works it reviews and gives no covariance of its own; the three works are not opened for this wiki, so this condition says what the source says and no more, and a statement under it states no more.
- A network's training objective is not a draw from such an ensemble: it is a fixed non-convex function of the parameters, built from the data and the architecture. A result under this condition is a statement about the typical landscape of the ensemble, and [[Critical points of a random function concentrate on a curve of index against error]] says so where it says it.
- The condition is on the objective and not on the data or the architecture, since the ensemble replaces all three by one random function; that is why a statement under it lists `data`, `target` and `architecture` as unreported rather than as conditions.