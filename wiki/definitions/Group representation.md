---
type: definition
kind: object
summary: A group representation is a homomorphism from a group to the invertible linear maps of a vector space, so that every group element acts as a linear map and the composition of elements is the composition of their maps.
source: "[[esteves2020theoretical]]"
locator: "Definition 4"
review: draft
---

Let $G$ be a group and $V$ a vector space over a field. A **representation** of $G$ on $V$ is a group homomorphism $\rho: G \to \mathbf{GL}(V)$ into the group of invertible linear maps of $V$: the map of a product is the product of the maps, $\rho(g_1 g_2) = \rho(g_1)\rho(g_2)$ for all $g_1, g_2 \in G$, and $\rho(e) = I$. Each $g \in G$ thus acts on $V$ by the linear map $\rho_g := \rho(g)$, and the action of a product of elements is the composition of the actions. When $V$ is finite-dimensional, the source's footnote identifies $\mathbf{GL}(V)$ with the group of invertible square matrices of the dimension of $V$. A subspace of $V$ invariant under every $\rho_g$ carries a subrepresentation, the restriction of $\rho$ to it; when the only subrepresentations are $V$ and the zero space, the representation is irreducible.

```quote
A group homomorphism between groups $G$ and $H$ is a map $f\colon G\to H$ such that $f(g_{1}g_{2})=f(g_{1})f(g_{2})$.
Let $G$ be a group and $V$ a vector space over some field.
A linear representation is a group homomorphism $\rho\colon G\to\mathbf{GL}(V)$,
where $\mathbf{GL}(V)$ is the general linear group.[...]
If $V$ is an inner product space and $\rho$ is continuous and preserves the inner product,
it is called a unitary representation.
```

> [!notation]
> - $G$ — the group whose action on the vector space the representation describes.
> - $g$ — an element of the group $G$.
> - $V$ — the vector space the group acts on: a space over a field, real or complex; finite-dimensional in the case the source's footnote names.
> - $\rho$ — the representation: it sends each group element to an invertible linear map of $V$; the map of the element $g$ is written $\rho_g$.
> - $\mathbf{GL}(V)$ — the group of invertible linear maps of $V$, the target of the representation; when $V$ is finite-dimensional, the invertible square matrices of the dimension of $V$.
> - $e$ — the identity element of the group $G$; $\rho(e)$ is the identity map $I$ of $V$.
> - $z$ — a point of the set on which the group acts, the argument of the function that the representation moves; the existing notes of this wiki write the action on signals and feature maps at a point $z$.

## Remarks

- The source writes the representation as `\rho`, its group as `G` and its vector space as `V`, as here; [[bronstein2021geometric]] writes its group elements as `\mathfrak{g}` and its representation as `\rho` too, and [[gibson2025equivariant]] writes its representation as `\phi` and its group as `G`.
- The definition is a homomorphism into the invertible linear maps of one vector space; a group action on a set that is not linear is not a representation. The action of a group on the functions on its set, the element moving the argument of the function, is a representation: the source's example is the left regular representation on the square-integrable functions on $G$ itself (its Example after Definition 4), and [[gibson2025equivariant]] writes it for the real-valued functions on a $G$-set, its Definition 2A.2. It is the representation that [[A group convolution is equivariant to the group action]] and [[A network is equivariant if and only if its linear layers are group convolutions]] are stated for.
- A representation whose maps preserve an inner product is unitary when the space is an inner product space and the maps are continuous (the source's Definition 4). Maschke's theorem, [[Every representation of a finite group decomposes into irreducibles]], is the source's statement that every representation of a finite group is a direct sum of irreps.
- The representation need not be faithful: different elements may act by the same map. It is faithful when $\rho(g) = I$ only for $g = e$.
- The dimension of $V$ is the dimension of the representation, and it is unrelated to the size of the group ([[bronstein2021geometric]]).