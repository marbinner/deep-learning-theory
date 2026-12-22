---
type: definition
kind: object
summary: "The largest set of target directions whose conditional mean, given the label and all the other target directions, is zero."
axis: target
source: "[[montanari2026phase]]"
locator: "Definition 1.1, Eq. (8)"
models: ["[[Multi-index models]]"]
uses: ["[[Multi-index model (definition)]]"]
review: draft
---

Let the input be standard Gaussian and let the label $y$ depend on it only through a fixed number $r$ of orthonormal directions, and on independent noise. Let $z \in \mathbb{R}^r$ be the vector of the projections of the input on these directions. For a subspace $\mathcal{U}$ of $\mathbb{R}^r$, write $z_{\mathcal{U}}$ for the projection of $z$ on $\mathcal{U}$ and $z_{\perp}$ for the rest. The subspace is **hard** when

$$\mathbb{E}\bigl[z_{\mathcal{U}} \mid y, z_{\perp}\bigr] = 0 .$$

The **hard subspace** $\mathcal{U}_{\mathrm{H}}$ of the target is the largest hard subspace. Its orthogonal complement is the **easy subspace**.

```quote
In words, along a hard subspace, the expectation of $P_{U}z$ carries no information even after conditioning on both the target and the orthogonal complement.
```

> [!notation]
> - $r$ — the number of orthonormal directions of the target.
> - $z$ — the vector of the projections of the input on the directions of the target; $z_{\mathcal{U}}$ is its projection on a subspace $\mathcal{U}$ and $z_{\perp}$ the rest.
> - $\mathcal{U}$ — a subspace of the space of the target directions.
> - $\mathcal{U}_{\mathrm{H}}$ — the hard subspace of the target.

## Remarks

- For a target of one direction, the direction is hard exactly when $\mathbb{E}[z \mid y] = 0$, that is, when the [[Generative exponent|generative exponent]] is at least two. Every target that depends on $\lvert z\rvert$ alone has this property.
- The source's example is a target of two directions that does not change when they are swapped. The difference of the two directions is hard and their sum is easy (Section 1.1.1).
- The definition conditions on the easy directions as well as on the label. The two subspaces of [[Hard directions of a multi-index target]] condition on the label alone and test polynomial or analytic functions of it. The hard subspace is contained in both of them: a projection whose mean is zero given the label and the easy directions has mean zero given the label alone. The converse fails, because an easy direction, once known, can reveal another one.
- The word hard refers to gradient descent in a fixed number of steps. It does not mean computationally hard: the source says so, and names algorithms that learn these directions from a number of examples proportional to the dimension (Sections 1.1.1 and 1.2).
