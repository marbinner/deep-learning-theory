---
type: definition
kind: quantity
aliases: [Manifold classification capacity]
summary: "The largest number of object manifolds per neural dimension that a perceptron readout can separate with a given margin, in the limit of many random manifolds."
source: "[[chung2018classification]]"
locator: "Section II, Eq. (7)"
review: draft
---

The **manifold capacity** of a [[Perceptron readout of object manifolds]] is the maximal load $\alpha_{\mathrm{M}}$ — the number of [[Object manifold|object manifolds]] per neural dimension — at which a weight vector that separates every manifold from every other with margin $\kappa$ still exists, for $P$ randomly labelled manifolds with high probability, in the limit $N, P \to \infty$ with the load and the manifold geometry fixed. It is the capacity of the readout for dichotomies of manifolds rather than of points: each manifold is an infinite set of points that must all land on the correct side, and the capacity counts how many such sets a single hyperplane can separate at once. At zero margin it is bounded below by the capacity for $P$ points and above by it plus the manifold dimension, and the replica calculation of [[chung2018classification]] gives it exactly as a functional of the statistics of the anchor points of the maximum-margin solution; in the high-dimensional regime it is described by the anchor radius and anchor dimension alone (Eq. (32) of the source).

```quote
We introduce the notation, $\alpha_{\text{M}}(\kappa)$, to denote the maximal load $\frac{P}{N}$ such that randomly labeled manifolds are linearly separable with a margin $\kappa$, with high probability.
```

> [!notation]
> - $\alpha_{\mathrm{M}}$ — the manifold capacity: the maximal number of separable manifolds per neural dimension at margin $\kappa$.
> - $\kappa$ — the margin required of every training pattern in the constraints; the source writes it `\kappa`.

## Remarks

- The source writes the load as `alpha` and the capacity as `\alpha_{\mathrm{M}}(\kappa)`; this wiki writes the load of a point-classification problem with a different letter ([[Critical storage capacity]]), and keeps $\alpha_{\mathrm{M}}$ here because it counts manifolds, not points, and is the symbol of [[chung2018classification]].
- The quantity is a property of the ensemble of manifolds and of the readout, not of a trained network: it says that a separating hyperplane exists, not that any algorithm finds one.
- Its relation to the [[Critical storage capacity|critical storage capacity]] of a [[Perceptron (definition)|perceptron]] on points: the point capacity is the manifold capacity of zero-dimensional manifolds, and the bounds of the manifold theory sandwich it between the point capacity and the point capacity shifted by the manifold dimension.
- The capacity depends on the geometry of the manifolds only through the two anchor measures in the high-dimensional regime; see [[Manifold anchor radius (definition)]] and [[Manifold anchor dimension (definition)]].