---
type: definition
kind: property
summary: "A representation is irreducible when its only subrepresentations are the whole space and the zero space: it has no proper invariant subspace, and so no part of it can be split off."
source: "[[esteves2020theoretical]]"
locator: "Definition 5"
about: ["[[Group representation theory]]"]
review: draft
---

Let $\rho: G \to \mathbf{GL}(V)$ be a [[Group representation|representation]] of the group $G$ on the vector space $V$, and let a subspace of $V$ be invariant under every $\rho_g$, so that the restriction of $\rho$ to it is a subrepresentation. The representation is **irreducible** when the only subrepresentations of $V$ are $V$ itself and the zero space: there is no proper nonzero invariant subspace, and the action on $V$ cannot be written as a direct sum of actions on smaller spaces.

```quote
Let $\rho\colon G\to\mathbf{GL}(V)$ be a representation of $G$ on a vector space $V$,
and $W$ be a vector subspace of $V$.
When $W$ is invariant under the action of $G$, i.e.,
for all $g\in G$ and $w\in W$ we have $\rho(g)(w)\in W$,
the restriction of $\rho$ to $W$ is a representation of $G$ on $W$, called a subrepresentation.
When the only subrepresentations of $\rho$ are $V$ and the zero vector space,
we call $\rho$ an irreducible representation or irrep.
```

> [!notation]
> - $G$ — the group whose action on the vector space the representation describes.
> - $g$ — an element of the group $G$.
> - $V$ — the vector space the group acts on: a space over a field, real or complex; finite-dimensional in the case the source's footnote names.
> - $\rho$ — the representation: it sends each group element to an invertible linear map of $V$.
> - $\mathbf{GL}(V)$ — the group of invertible linear maps of $V$, as in [[Group representation]].

## Remarks

- The source calls an irreducible representation an irrep, and writes its group as `G`, its vector space as `V` and its invariant subspace as `W`; this note writes no symbol for the subspace, because the wiki reserves $W$ for the weight matrix.
- Irreducibility is a property of the pair (representation, space): the same action can be irreducible on one space and reducible on a larger one. The source's example is the action of the rotation group of three-dimensional space on the vector space of $3\times 3$ real matrices, each matrix carried to its conjugate by a group element: reducible on the whole space, irreducible on the antisymmetric matrices inside it (its Example after Definition 5).
- A representation with no proper invariant subspace is the building block of the theory: [[Every representation of a finite group decomposes into irreducibles]] says that every representation of a finite group is a direct sum of irreducibles, and [[gibson2025equivariant]] calls the simple representations "the elements or primes of the theory".
- The source derives the irreducible representations of the special linear, special unitary and rotation groups in Section 4.4, with the spherical harmonics as the special functions that arise in the process, after the Peter–Weyl theorem of Section 4.1; the introduction announces this derivation (lines 104–107).