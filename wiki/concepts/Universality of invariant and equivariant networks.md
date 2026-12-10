---
type: concept
summary: "Which symmetric functions an architecture that respects a symmetry can represent."
home:
  - "[[Architectures]]"
  - "[[Expressivity]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Equivariant networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> An architecture built to respect a symmetry represents every continuous symmetric function only when its form matches the symmetry: on sets, a sum-decomposition is universal once its latent space is large enough, while a network that maps each element on its own is not equivariant universal until one layer mixes the elements.

**Universality of invariant and equivariant networks** is the question of which functions an architecture that respects a symmetry can represent. The constraint is the object of study rather than an obstacle: a network whose layers commute with a group can compute only invariant or equivariant functions, and universality asks whether the converse holds, that is, whether every continuous symmetric function is one that the architecture computes with suitable weights. The answers on this page are for sets, where the symmetry is a permutation of the elements. A function on a finite set whose elements come from a countable universe is permutation invariant exactly when it is a sum of per-element features followed by an output map ([[A permutation-invariant function on a countable universe is a sum-decomposition]]); with continuous maps and a fixed set size the same form is universal, and below the size of the set some invariant function is out of reach ([[A continuous permutation-invariant function on sets is approximated by a sum-decomposition architecture]], [[A sum-decomposition with a latent dimension below the set size is not universal]]). For equivariant maps, one linear transmission layer is the difference between a network that is universal and one that is not ([[PointNet with a linear transmission layer is equivariant universal]], [[PointNet is not equivariant universal]]). Every one of these results is about representability; none says that training finds the representation.

## Intuition

A network is invariant under a group when the output does not change as the group acts on the input, and equivariant when the output changes in the same way as the input. For sets the group is the symmetric group: any permutation of the elements is allowed, so the output of an invariant function depends on the multiset of elements and not on their order, and the output of an equivariant function permutes with them. Building the symmetry into the architecture means that every function the network can compute is already symmetric, so the question of universality is whether the architecture's symmetric functions are all of them.

Summing a per-element feature is the canonical way to make a network order-free: a sum does not see the order of its terms. The resulting form, an output map applied to the sum of a per-element map, is a [[Sum-decomposition]], and a network that computes it is a [[Sum-decomposition architecture]]. What the sum can carry is the whole question. If the latent space is small, the sum loses information about the set, and a function that depends on that lost information cannot be recovered by any output map; if it is large enough, the per-element features separate the sets of the given size, and the output map can do the rest ([[wagstaff2019limitations]]). A network that maps each element separately, with no sum, is at the other extreme: its output at an element depends on that element alone, so no such network can compute a function in which one element's output depends on the others.

The difference between the invariant and the equivariant case is what the network must produce. For an invariant function one number is enough at the end, so a sum followed by an output map is the natural form. For an equivariant function every element needs an output, and a per-element map alone cannot let one element see the others; a layer that carries a function of the whole set to every element is what supplies the missing information, and one such layer suffices ([[PointNet with a linear transmission layer is equivariant universal]]).

## The smallest model that shows it

Take sets of $N$ real numbers and the invariant function that adds them up. It is a sum-decomposition with the identity as the per-element map and the identity as the output map, and it is the example that shows why summing works: the sum is blind to order, and the output map reads the one number it needs. A function such as the largest element is approached by a limit of sum-decompositions in the source's examples ([[zaheer2017deep]], Appendix A); on a compact interval and for a fixed set size, the source's Theorem 7 gives an exact continuous decomposition.

The smallest equivariant case is a set of two vectors and the map that gives each element the sum of the two. Its output at one element depends on the other, so a [[PointNet]] — one shared map applied to each element, with nothing mixed — cannot compute it: at the input with a single coordinate equal to one and at the zero input, the sum changes by one while the element that carries the output does not change, so no per-element function is within $1/2$ of the sum at every element ([[PointNet is not equivariant universal]]). One linear transmission layer, which adds a learned linear function of the sum of the elements to every element, is enough to make the architecture equivariant universal ([[PointNet with a linear transmission layer is equivariant universal]]).

## Formal statement

The exact characterization, for a countable universe and with no continuity assumed, is the source of the sum form:

![[A permutation-invariant function on a countable universe is a sum-decomposition]]

With continuous maps and a fixed set size, the sum form is universal on compact sets; this is the invariant case of the paper's construction for compact groups:

![[A continuous permutation-invariant function on sets is approximated by a sum-decomposition architecture]]

The latent space cannot be made arbitrarily small: below the size of the set, some continuous invariant function is out of reach of every continuous sum-decomposition:

![[A sum-decomposition with a latent dimension below the set size is not universal]]

For equivariant maps, the negative and the positive result stand side by side, and the difference between them is one layer:

![[PointNet is not equivariant universal]]

![[PointNet with a linear transmission layer is equivariant universal]]

## Evidence and limits

The results are theorems about representability, and their limits are of three kinds. First, none of them says that training finds the weights the theorem exhibits: [[A continuous permutation-invariant function on sets is approximated by a sum-decomposition architecture]] and [[PointNet with a linear transmission layer is equivariant universal]] are existential constructions, and the sources say so. Second, the invariant approximation is uniform on compact sets and comes with no rate, so the statement gives no bound on the widths; the equivariant result is stated on the unit cube and in the sup norm over it. Third, the exact characterization of the countable case uses maps that need not be continuous, and for some invariant functions every sum-decomposition has a discontinuous per-element map ([[wagstaff2019limitations]], Theorem 3.1). With continuous maps, a latent dimension below the set size is not enough for every invariant function ([[A sum-decomposition with a latent dimension below the set size is not universal]]), and a latent dimension equal to the set size is sufficient ([[wagstaff2019limitations]], Theorem 4.3).

The lower bound is about representing every continuous invariant function, not every function: the mean, for instance, can be represented in a lower-dimensional space, and the source says that a large enough latent space is necessary but not sufficient for a trained model to reach the target ([[wagstaff2019limitations]], Section 4.1). The equivariant results are stated for the permutation group on sets of vectors; they do not by themselves say what an architecture for graphs or for images can represent, where the symmetry group and the domain are different.

The sources also treat groups beyond permutations, and their results are of the same form. For a compact group and finite-dimensional representations, a shallow network with an intermediate polynomial layer built from a finite generating set of polynomial invariants and equivariants approximates every continuous invariant or equivariant map uniformly on compact sets ([[yarotsky2022universal]], Propositions 2.3 and 2.4; the symmetrized construction is Proposition 2.2). For translations on square-integrable signals, a map is approximated by convnets without pooling if and only if it is continuous and translation-equivariant, and by convnets with pooling if and only if it is continuous, in the sense of approximation that the paper defines ([[yarotsky2022universal]], Theorems 3.1 and 3.2); for rigid planar motions the analogous characterization holds for the paper's charge-conserving convnets (Theorem 4.1). The general compact-group construction is not explicit: it needs a generating set of polynomial invariants and equivariants, which the paper says is not easy to find (Section 2.3), and the translation and rigid-motion results are stated in the limit of continuous signals on the whole space, not for a finite grid (Sections 3 and 4).

No figure of the wiki plots the functions on this page, so the page shows none.

## Relation to other ideas

The symmetry-free version of the question is the [[Universal approximation theorem]]: a single hidden layer approximates every continuous function on a compact set, and the results here ask the same question with the target and the architecture restricted to the same symmetry. The restriction changes the answer in both directions: a sum-decomposition is universal ([[A continuous permutation-invariant function on sets is approximated by a sum-decomposition architecture]]), and a per-element network is not ([[PointNet is not equivariant universal]]).

The same constraint appears in the theory of graph networks. A [[Message-passing GNN]] aggregates a permutation-invariant function of the neighbours' features at every node, so its layers are equivariant by construction, and the question of what it can distinguish is the question of this page seen through the symmetry ([[Expressivity of graph neural networks]]). A transformer block is permutation equivariant for the same reason, and a transformer of constant width approximates every continuous permutation-equivariant sequence-to-sequence function ([[A constant-width transformer approximates every continuous permutation-equivariant sequence-to-sequence function]]); the same page shows what trainable positional encodings add when the target is not equivariant ([[Expressivity of transformers]]).

The general question, for an arbitrary group and an arbitrary domain, is the subject of [[Geometric deep learning]]: the group, its representations and the layers that commute with them. For a compact group the answer of [[yarotsky2022universal]] is a complete construction from polynomial invariants and equivariants; for the groups of translations and rigid planar motions, which are not compact, the paper proves if-and-only-if statements in the limit of continuous signals on the whole space (its Sections 3 and 4).
