---
type: assumption
summary: Every pair of transformations of the ambient set moves the inputs by at most a fixed multiple of the distance it moves them in its own space.
axis: data
source: "[[petrache2023approximation]]"
locator: "Section 5, before Theorem 5.2"
review: draft
---

A set of transformations acts on the input space and carries a distance of its own. The action has **bounded distortion** when there is a constant $\mathrm{dis}$ such that for every pair of transformations of the set and every input $x$ on which the action is defined,

$$\mathsf{d}(\tau \cdot x, \tau' \cdot x) \le \mathrm{dis}\,\mathsf{d}_G(\tau, \tau'),$$

where $\mathsf{d}$ is the distance on the inputs and $\mathsf{d}_G$ the distance on the transformations. This is the condition the source states, for a pair of transformations; it bounds how far the action moves an input per unit the two transformations move in their own space. The set need not be a group and the source does not guarantee an element that fixes every input, so the condition is stated for a pair and not relative to an identity. A compact Lie group acting on a compact manifold with a metric averaged over its Haar measure satisfies this, and so does a finite group with the word distance.

```quote
Let $\mathsf{ddim}(G)$ be the doubling dimension of $G$, and assume that for all $g\in G$ such that the action of $g$ over $\mathcal{X}$ is defined, it holds that $\mathsf{d}(g\cdot x,g^{\prime}\cdot x)\leq L^{\prime}\mathsf{d}_{G}(g,g^{\prime})$.
```

> [!notation]
> - $\mathsf{d}$ — the distance on the input space, and $\mathsf{d}_G$ the distance on the set of transformations, which respects composition: for a finite group it is the minimum number of generators that express one transformation times the inverse of another. The two share one name with a subscript that says on which space the distance is measured, as a distance between functions does in the sequence-to-sequence notes of the catalogue; the subscript is a letter, and so an index, and is not part of either name.
> - $\tau, \tau'$ — two elements of the set of transformations: the pair the condition is stated for.
> - $G$ — the set of transformations of the inputs and of the labels; a group when $\varepsilon_{\mathrm{eq}} = 0$, and in general not.
> - $\varepsilon_{\mathrm{eq}}$ — the equivariance error the enforced symmetry allows, written by the source with the plain epsilon of its own notation.
> - $\mathrm{dis}$ — the constant of the bounded distortion: how far the action moves an input per unit the two transformations move in their own space.

## Remarks

- The source states the condition for a pair of transformations and for every input on which the action of the two is defined; it does not single out an element that fixes every input, and the set need not be a group, so the condition is not stated relative to an identity.
- This is a condition on the action alone: it says nothing about the data distribution and nothing about the target. [[The data space is compact]] and [[Inputs uniform on a compact manifold]] are conditions on the space and on the distribution, and can hold without it.
- The constant enters the approximation-error bound of Theorem 5.2 of the source linearly, so a group whose action oscillates greatly on the inputs makes the enforced symmetry more expensive.
- Corollary 4.3 of the same source needs two such bounds, one for the action on the representatives of the orbits and one for the separation of the orbits of two transformations; the second is a condition on the set of transformations and not on the inputs.