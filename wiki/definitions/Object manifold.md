---
type: definition
kind: object
aliases: [Perceptual manifold, Object manifold]
summary: "The set of neural population responses to all the physical variants of one object: a compact set in an affine subspace of the neural state space, one manifold per object."
source: "[[chung2016linear]]"
locator: "Sections \"Line segments\" and \"$D$-dimensional balls\""
review: draft
---

An **object manifold** is the set of population responses of $N$ neurons to every stimulus variant of one object that does not change its identity — its orientation, position, scale, intensity and the like. In the model of [[chung2016linear]] the $P$ manifolds of $P$ objects are compact subsets of affine subspaces of $\mathbb{R}^{N}$: the $\mu$-th manifold is

$$M^{\mu} = \left\{ c^{\mu} + \rho \sum_{i=1}^{D} s_{i} u_{i}^{\mu} \;:\; \lVert s \rVert \le 1 \right\} ,$$

with center $c^{\mu} \in \mathbb{R}^{N}$, $D$ basis vectors $u_{i}^{\mu} \in \mathbb{R}^{N}$ spanning the directions along which the responses vary — orthonormal in the large $N$ limit, as [[chung2018classification]] states for its manifolds — a shape set constraining the coordinates $s \in \mathbb{R}^{D}$, and a radius $\rho$ that measures the extent of the manifold relative to the distance between the centers. The choice of shape set gives the geometry: $\lVert s \rVert \le 1$ an $\ell_2$ ball, $\lVert s \rVert_1 \le 1$ an $\ell_1$ ball, and a one-dimensional segment $\{c^\mu + \rho s u^\mu : -1 \le s \le 1\}$ the simplest manifold of all. The dimension $D$ of the affine subspace is the number of variables along which the responses of this object vary.

```quote
We consider simple convex hull geometries as $D$-dimensional balls embedded in $N$-dimensions: $\left\{\mathbf{x}^{\mu}+R\sum_{i=1}^{D}s_{i}\mathbf{u}_{i}^{\mu}\right\}$, so that the $\mu$-th manifold is centered at the vector $\mathbf{x}^{\mu}\in\mathcal{R}^{N}$ and its extent is described by a set of $D$ basis vectors $\left\{\mathbf{u}_{i}^{\mu}\in\mathcal{R}^{N},\>i=1,...,D\right\}$. The points in each manifold are parameterized by the $D$-dimensional vector $\vec{s}\in\mathcal{R}^{D}$ whose Euclidean norm is constrained by: $\left\|\vec{s}\right\|\leq 1$ and the radius of the balls are quantified by $R$.
```

> [!notation]
> - $N$ — the dimension of the neural state space: the number of neurons whose responses are read out.
> - $P$ — the number of objects, and so of manifolds, in the ensemble.
> - $D$ — the affine dimension of a manifold, held fixed in the limit; its shape set $\mathcal{S}$ is the set of $D+1$ affine coordinates in [[chung2018classification]].
> - $\mathcal{S}$ — the shape set of the manifold, the set of its $D+1$ affine coordinates, as in [[chung2018classification]].
> - $\rho$ — the radius of a manifold: its extent relative to the distance between the centers.
> - $M^{\mu}$ — the $\mu$-th object manifold, a compact set in an affine subspace of $\mathbb{R}^{N}$.
> - $c^\mu$ — the center of the $\mu$-th manifold, the point about which the manifold's extent is parameterized; for the ring manifolds of [[chung2018classification]] it is the mean over $\theta$ of the population response, and for general manifolds the source defines it by the Steiner point of its shape (Eq. (27) of [[chung2018classification]]).
> - $u_i^\mu$ — the $i$-th orthonormal basis vector of the affine subspace of the $\mu$-th manifold.
> - $s$ — the coordinates of a point of a manifold within its affine subspace, confined to the shape set.
> - $\mu$ — the index of a manifold, from $1$ to $P$.

## Remarks

- The source writes the center of the $\mu$-th manifold as `x^\mu`, the basis vectors as `u^\mu_i`, the radius as `R` and the in-manifold coordinates as `s_i`; this note writes them as $c^\mu$, $u_i^\mu$, $\rho$ and $s$, because $x$ is an input of a learning problem and $R$ is the risk in the wiki's notation.
- In [[chung2018classification]] the manifold is a compact subset of a $D$-dimensional affine subspace with an arbitrary shape set, written `S` in that paper, in the $D+1$ affine coordinates, which allows the manifold to sit off the center of its subspace; the ball above is the centered, symmetric special case.
- The definition is of the object, not of the task: the readout that must separate the manifolds is the [[Perceptron readout of object manifolds]], and what makes one set of manifolds easier to separate than another is its [[Manifold anchor radius (definition)|anchor radius]] and [[Manifold anchor dimension (definition)|anchor dimension]].
- A manifold stands for the whole continuum of variants of one object; a finite data set samples it at finitely many points, and the theory of [[chung2016linear]] classifies the fully observed manifolds, not the samples (Section "Discussion").