---
type: assumption
summary: "The manifold basis vectors are i.i.d. Gaussian, the translation-vector norms are equal and normalized to one, the binary labels are random and balanced, and the dimension and the number of manifolds grow together at a fixed load."
axis: [data, target]
source: "[[chung2018classification]]"
locator: "Section III, before Eq. (8)"
review: draft
---

The [[Object manifold|object manifolds]] of the theory of [[chung2018classification]] are random: the components of the basis vectors $u_{i}^{\mu}$ are drawn independently from identical Gaussian distributions with zero mean and variance $\frac{1}{N}$, so that the affine subspaces of different manifolds are randomly oriented with respect to each other; the $P$ norms $\lVert c^{\mu} \rVert$ of the orthogonal translation vectors are all the same and normalized to $1$ (Section II of the source); and the binary labels $y^{\mu} \in \{-1, 1\}$ are assigned to the manifolds randomly with equal probability. The limit is the thermodynamic one, $N, P \to \infty$ with the load $\alpha = P/N$ finite, the manifold geometry $\mathcal{S}$ in $\mathbb{R}^{D+1}$ and its affine dimension $D$ held fixed. The labels are balanced, so the separating hyperplane passes through the origin and no bias is needed; [[chung2018classification]] adds a bias in Section VI, where the labels are unbalanced.

```quote
The position of an affine subspace relative to the origin can be defined via the translation vector that is closest to the origin. This orthogonal translation vector $\mathbf{c}^{\mu}$ is perpendicular to all the affine displacement vectors in $M^{\mu}$, so that all the points in the affine subspace have equal projections on $\mathbf{c}^{\mu}$, i.e., $\vec{\mathbf{x}}^{\mu}\cdot\mathbf{c}^{\mu}=\left\|\mathbf{c}^{\mu}\right\|^{2}$ for all $\mathbf{x}^{\mu}\in M^{\mu}$ (Fig. 2). [...] We will further assume for simplicity that the $P$ norms$\left\|\mathbf{c}^{\mu}\right\|$ are all the same and normalized to $1$. [...]

Specifically, we will assume that the individual components of $\mathbf{u}_{i}^{\mu}$ are drawn independently and from identical Gaussian distributions with zero mean and variance $\frac{1}{N}$, and that the binary labels $y^{\mu}=\pm 1$ are randomly assigned to each manifold with equal probabilities. We will study the thermodynamic limit where $N,P\rightarrow\infty$, but with a finite load $\alpha=\frac{P}{N}$. In addition, the manifold geometries as specified by the set $\mathcal{S}$ in $\mathbb{R}^{D+1}$, and in particular their affine dimension, $D$, is held fixed in the thermodynamic limit.
```

> [!notation]
> - $\alpha$ — the load of the manifold ensemble: the number of manifolds per neural dimension, $\alpha = P/N$. The wiki writes the load of a point-classification problem as $\omega$ ([[Critical storage capacity]]).
> - $\mathcal{S}$ — the shape set of the manifold, the set of its $D+1$ affine coordinates, as in [[chung2018classification]].
> - $N$ — the dimension of the neural state space.
> - $P$ — the number of manifolds.
> - $D$ — the affine dimension of a manifold, held fixed in the limit; its shape set $\mathcal{S}$ is the set of $D+1$ affine coordinates in [[chung2018classification]].

## Remarks

- The source writes the basis vectors as `\mathbf{u}_{i}^{\mu}` and the labels as `y^{\mu}`; this note writes them as $u_{i}^{\mu}$ and $y^{\mu}$, and the load as $\alpha$, the source's symbol, rather than the wiki's $\omega$, because it counts manifolds, not points.
- The assumption bundles the randomness of the geometry, of the labels and of the limit, because the three are stated together in the source and the capacity formulas hold for the ensemble they define; [[Manifold capacity (definition)|manifold capacity]] is defined as a property of this ensemble.
- Correlations between the affine subspaces of different manifolds are excluded: the source lists center-center and direction-direction correlations as extensions left to future work (Section VII).
- The labels are balanced; the sparsity of Section VI of the source — the fraction of positively labelled manifolds — is a separate condition, and the capacity of that section reduces to this one when the fraction is one half.