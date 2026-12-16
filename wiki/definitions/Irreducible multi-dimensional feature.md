---
type: definition
kind: object
summary: A feature whose values fill a subspace of more than one dimension so that no rotation and translation splits it into independent parts or into a mixture with a lower-dimensional part.
source: "[[engels2024not]]"
locator: "Definition 1 and Definition 2"
review: draft
---

A **feature** is a function $g$ that maps a subset of the input space into $\mathbb{R}^{D}$; it is *active* on that subset, and the input distribution induces a probability density $q$ over its values on it. The feature is **reducible** if some rotation and translation splits it into parts $u$ and $v$ — the first $k$ and the remaining $D-k$ coordinates of an affine image of $g$ — whose joint density $q(u,v)$ is either separable, $q(u,v) = q(u)\,q(v)$, or a mixture: a sum of two distributions with disjoint support, one of them lower dimensional, $q(u,v) = \omega\,q(u)\,\delta_0(v) + (1-\omega)\,q'(u,v)$, where $\omega \in (0,1)$ is a mixing weight, $\delta_0$ is the Dirac mass at zero, and $q'$ is a density supported off $v = 0$. The first term is supported on the event $v = 0$ and the second off it, so the two have disjoint support: one part is active only where the other is zero, and the two cannot be active at the same time. A feature is an **irreducible multi-dimensional feature** when it is not reducible: no rotation and translation makes its density a product of its parts or a mixture of one part with a point mass at zero. A circle in the plane whose angle is uniform is an example the definition is built for: no rotation makes the two coordinates independent, since every direction's projection takes every value in an interval, and no rotation puts a positive part of the circle at zero in one coordinate while the other varies, since a projection is zero only at the two points orthogonal to it. The source does not prove this for the circle; it measures it with the two indices of Definition 3 and reports that the day cluster scores highly ([[engels2024not]], Section 4).

```quote
We define a $d_{f}$-dimensional feature as a function ${\mathbf{f}}$ that maps a subset of the input space into $\mathbb{R}^{d_{f}}$. [...] A feature ${\mathbf{f}}$ is reducible into features ${\mathbf{a}}$ and ${\mathbf{b}}$ if there exists an affine transformation [...] for some orthonormal $d_{f}\times d_{f}$ matrix ${\mathbf{R}}$ and additive constant ${\mathbf{c}}$, such that the transformed feature probability distribution $p({\mathbf{a}},{\mathbf{b}})$ satisfies at least one of these conditions: [...] $p$ is separable, i.e., factorizable as a product of its marginal distributions: [...] $p$ is a mixture, i.e., a sum of disjoint distributions, one of which is lower dimensional: [...] We term a feature irreducible if it is not reducible, i.e., if no rotation and translation makes it separable or a mixture.
```

> [!notation]
> - $g$ — an irreducible feature, a function from a subset of the input space into $\mathbb{R}^{D}$.
> - $D$ — the dimension of the feature subspace, at least two.
> - $u$, $v$ — the two parts of a feature after an affine transformation: the first $k$ and the remaining $D-k$ coordinates.
> - $q$ — the probability density of a feature's values on the subset where it is active; in a mixture, $q'$ names the density of the second term, supported off $v = 0$.
> - $\omega$ — the weight of the lower-dimensional part in a mixture, in $(0,1)$.
> - $\delta_0$ — the Dirac mass at zero, the distribution concentrated on one point.

## Remarks

The source writes the feature as `f`, its dimension as `d_f`, the parts as `a` and `b`, the density as `p` and the weight as `w` (written $\omega$ here); this note writes $g$, $D$, $u$, $v$, $q$ and $\omega$. The source prints the mixture as `p(a,b) = w p(a) delta(b) + (1-w) p(a,b)`, reusing `p(a,b)` for both terms; read as written the two terms overlap off $v = 0$ and are not disjoint. The source's own gloss is that a mixture is "a sum of disjoint distributions, one of which is lower dimensional", so the second term is a density $q'$ supported off $v = 0$, which is what this note writes; the first term, $q(u)\,\delta_0(v)$, is the lower-dimensional part, a copy of the marginal of $u$ placed on the event $v = 0$. The definition says nothing about the norm of the values: a feature whose values fill a ball, a cone or a circle is irreducible if no split of its distribution is a product or a mixture. The source's own examples are a one-hot encoding along a simplex and a normal distribution as mixtures, and a normal distribution as separable, since any multidimensional Gaussian can be rotated to a diagonal covariance matrix; in natural language a mixture might be a one-hot encoding of "breed of dog" and a separable distribution the "latitude" and "longitude" of location tokens ([[engels2024not]], Section 3.1). A feature whose distribution is a normal distribution is thus reducible, since a rotation diagonalizes its covariance.

A feature with $D = 1$ is one-dimensional; the term *multi-dimensional feature* is used for the case $D \ge 2$, and *irreducible* for the case in which the higher dimension cannot be removed. The source says the features it finds are "linear" in that they lie in a low-dimensional linear subspace, and "non-linear" in that the subspace is not one-dimensional ([[engels2024not]], footnote 1 of Section 1).
