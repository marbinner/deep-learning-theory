---
type: definition
kind: property
summary: Two models of the same data are linearly identifiable when their representations of an input, and their maps of a target, differ only by invertible linear transformations.
source: "[[roeder2021linear]]"
locator: "Definition 1"
review: draft
---

Let two models assign a distribution $q_\theta(y \mid x, \mathcal{T})$ to a target $y$ given an input $x$ and a set $\mathcal{T}$ of candidate targets, one model with representation $h$ and context map $c$, the other with $h'$ and $c'$. They are **linearly identifiable** if, whenever they assign the same conditional distribution, there are invertible matrices $A$ and $G$ with

$$h'(x) = A\,h(x), \qquad c'(y) = G\,c(y)$$

for every input $x$ and every target $y$. That is, a second model that fits the data as well as the first differs from it only by an invertible linear map of the representation and an invertible linear map of the context map.

```quote
Let $\stackrel{{\scriptstyle\text{\scalebox{.75}{L}}}}{{\sim}}$ be a pairwise relation on $\Theta$ defined as: $\displaystyle\bm{\theta}^{\prime}\stackrel{{\scriptstyle\text{\scalebox{.75}{L}}}}{{\sim}}\bm{\theta}^{*}\iff{{\mathbf{f}}^{\prime}({\mathbf{x}})={\bm{A}}{\mathbf{f}}^{*}({\mathbf{x}})\atop{\mathbf{g}}^{\prime}({\mathbf{y}})={\bm{B}}{\mathbf{g}}^{*}({\mathbf{y}})}$ (3) where ${\bm{A}}$ and ${\bm{B}}$ are invertible $M\times M$ matrices. See Appendix B for proof that $\stackrel{{\scriptstyle\text{\scalebox{.75}{L}}}}{{\sim}}$ is an equivalence relation. In the remainder, we refer to identifiability up to the equivalence relation $\stackrel{{\scriptstyle\text{\scalebox{.75}{L}}}}{{\sim}}$ as $\stackrel{{\scriptstyle\text{\scalebox{.75}{L}}}}{{\sim}}$-identifiable or linearly identifiable.
```

> [!notation]
> - $h$ — the representation: the vector that a model computes for an input. The source writes `f`.
> - $c$ — the context map: the vector that a model computes for a target. The source writes `g`.
> - $\mathcal{T}$ — the set of candidate targets among which a model chooses for a given input. The source writes `S`.
> - $M$ — the dimension of the representation and of the context map.
> - $q_\theta$ — the conditional distribution that a model with parameters $\theta$ assigns to a target, given an input and the set of candidate targets.
> - $A$ — an invertible matrix relating the statistics of two parameter values.
> - $G$ — an invertible matrix relating the context maps of two models.

## Remarks

The definition is the equivalence relation of the source: two parameter values are equivalent when the representation and the context map of one are invertible linear images of those of the other. Applied to a model that assigns the same distribution to the observations, it gives the property that the source calls linearly identifiable. The source writes the second matrix `B`, which this wiki uses for the batch size.

Two models can be linearly identifiable and still disagree by more than a rotation: any invertible matrix is allowed, so the representation of a second model is not comparable coordinate by coordinate with the first. What is preserved is the linear structure, not the axes.

The source's relation also contains an invertible matrix for the context map, because it proves the result for the pair of maps and not for the representation alone.
