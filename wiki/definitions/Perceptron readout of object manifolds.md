---
type: definition
kind: object
aliases: [Linear manifold readout, Perceptron readout]
summary: "A perceptron that assigns one label to each of several object manifolds and must classify every point of every manifold, with a margin; the decoder whose capacity is the manifold capacity."
axis: architecture
models: ["[[Perceptron]]"]
source: "[[chung2016linear]]"
locator: "Sections \"Line segments\" and \"Replica theory\""
review: draft
---

A **perceptron readout of object manifolds** is a [[Perceptron (definition)|perceptron]] with weight vector $w \in \mathbb{R}^{N}$ that reads $P$ [[Object manifold|object manifolds]] $M^{1}, \dots, M^{P}$ in $\mathbb{R}^{N}$, each with a binary label $y^{\mu} \in \{-1, 1\}$, and separates them with a margin $\kappa \ge 0$: every point of every manifold lies on the correct side of the hyperplane at least $\kappa$ away,

$$y^{\mu} w^\top x \ge \kappa \lVert w \rVert \qquad \text{for all } \mu \text{ and all } x \in M^{\mu} .$$

Since each manifold is convex in the models worked out, this is a condition on finitely many or on the boundary points only: for a line segment it is the pair of endpoints, for a ball its surface. The readout is the decoder of a downstream network in the source's model of sensory hierarchies: the manifolds are the responses of an upstream layer, and the question is whether one linear layer can tell the objects apart despite the variability within each.

```quote
Hence, we are interested in maximum margin solutions, i.e., weight vectors $\mathbf{w}$ that yield the maximum possible value for $\kappa$. Since line segments are convex, only the endpoints of each line segment need to be checked, namely $\min\,h_{0}^{\mu}\pm Rh^{\mu}=h_{0}^{\mu}-R\left|h^{\mu}\right|\geq\kappa$ where $h_{0}^{\mu}=||\mathbf{w}||^{-1}y^{\mu}\mathbf{w}\cdot\mathbf{x}^{\mu}$ are the fields induced by the centers and $h^{\mu}=||\mathbf{w}||^{-1}y^{\mu}\mathbf{w}\cdot\mathbf{u}^{\mu}$ are the fields induced by the line directions.
```

> [!notation]
> - $\kappa$ — the margin required of every training pattern in the constraints; the source writes it `\kappa`.
> - $\mu$ — the index of a manifold, from $1$ to $P$.

## Remarks

- The source normalizes the weight vector to $\lVert w \rVert^{2} = N$ and writes the constraint as the margin condition for the endpoints of the segments; this note divides by $\lVert w \rVert$ so that $\kappa$ is a distance and not a field, and writes the hyperplane as passing through the origin, as the source does for the balanced case.
- The manifold capacity is defined at the largest load $P/N$ at which such a $w$ exists for random manifolds and random labels; see [[Manifold capacity]].
- A bias is absent in the source's balanced setting; [[chung2018classification]] adds one, for imbalanced label statistics (Section VI.1).
- The readout is linear by assumption; the source discusses nonlinear readouts and deep networks only as the place where such a linear readout would sit (Section "Discussion").