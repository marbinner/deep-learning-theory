---
type: result
kind: theorem
summary: A feed-forward network whose layers are indexed by quotient spaces of a compact group is equivariant to the group if and only if each of its linear layers is a group convolution.
rigor: proved
provenance: published
source: "[[kondor2018generalization]]"
locator: "Theorem 1"
assumes: ["[[Equivariant network (definition)]]", "[[Group convolutional network (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Equivariant networks]]"]
review: draft
---

Let $G$ be a compact group, and let $\mathcal{N}$ be a feed-forward network of $L+1$ layers whose layer $\ell$ is indexed by the quotient space $G/A_\ell$ for a subgroup $A_\ell$ of $G$. Then $\mathcal{N}$ is $G$-equivariant, in the sense of [[Equivariant network (definition)]], if and only if it is a [[Group convolutional network (definition)]]: each of its linear layers is a group convolution with a filter.

```quote
Let $G$ be a compact group and $\mathcal{N}$ be an $L+1$ layer feed-forward neural network in which the $\ell$’th index set is of the form $\mathcal{X}_{\ell}=G/H_{\ell}$, where $H_{\ell}$ is some subgroup of $G$. Then $\mathcal{N}$ is equivariant to the action of $G$ in the sense of Definition 3 if and only if it is a $G$-CNN.
```

## Proof

Theorem 1 of [[kondor2018generalization]]. The forward direction is an elementary computation: convolve a transformed activation and substitute the group element, which moves the transformation through the convolution. The converse, that every equivariant linear layer is a convolution, is proved in Appendix E of the source from the representation theory of compact groups: the layer is decomposed into its irreducible components, Schur's lemma restricts an equivariant map between irreducible representations to a multiple of a fixed map, and the components are assembled into a convolution with a filter.

## Remarks

- The statement is about a network whose layers are all indexed by quotient spaces of the same group $G$. It does not cover a network that is equivariant to a product of groups acting differently on different layers.
- The theorem says nothing about how many parameters the network needs, what it can represent, or whether training finds an equivariant network: every $G$-convolutional network is equivariant, and every equivariant one of this form is convolutional, and both sides are fixed by the architecture alone.
- The compactness of $G$ is used in the converse, through the decomposition of a representation into irreducibles. The plane on which an ordinary convolutional network lives is not compact, and the source says that its analysis extends to it, with small modifications, because the plane is one of a handful of exceptional non-compact groups.
