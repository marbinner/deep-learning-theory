---
type: framework
summary: "A framework that derives neural architectures from the symmetries and scale structure of the data domain, through a blueprint of equivariant layers, invariant pooling and coarsening."
home: "[[Frameworks]]"
prerequisites: []
review: draft
---

> [!claim]
> Geometric deep learning derives an architecture from the symmetries of its domain: a local equivariant map, a global invariant map and a coarsening operator, composed, give a network that respects the symmetry; and a network whose layers are indexed by quotient spaces of a compact group is equivariant exactly when each of its linear layers is a group convolution.

**Geometric deep learning** is a framework that treats the symmetry and the scale structure of the data domain as the source of an architecture's inductive bias. It starts from the observation that learning a generic function in high dimension needs a number of samples exponential in the dimension, and that the inputs of the tasks deep learning solves are not generic: they are signals on a domain — a grid, a graph, a sphere, a manifold — whose geometry restricts the targets that occur. The framework's constructive content is a blueprint: a local equivariant map, a global invariant map and a coarsening operator, composed into a network. Its formal content, in the results this page embeds, is two results about equivariant networks: a network whose layers are indexed by quotient spaces of a compact group is equivariant exactly when it is a group convolutional network, and the networks obtained by averaging a one-hidden-layer network over the group approximate every continuous equivariant map between finite-dimensional representations of the group, uniformly on compact sets. It is a framework in the sense of this wiki: it produces representation theorems about a class of architectures, not a formula for the risk of a trained network.

## The idea

The starting point is a negative result about learning without structure. [[bronstein2021geometric]] recall that a $1$-Lipschitz function on a $d$-dimensional domain cannot be pinned down from a number of samples that is polynomial in $d$: unless the sample covers most of the $2^d$ cells of a grid of the domain, the error stays bounded away from zero (Section 2.2). The same holds for a global smoothness assumption: the minimax rate for a Sobolev class improves with the smoothness only when the smoothness grows with the dimension (Section 2.2). What rescues learning is therefore not a better estimator of a generic function but a restriction on the functions that can occur, and the framework takes that restriction from the geometry of the domain.

The survey names two geometric priors. The first is **symmetry**: a transformation that leaves a property of an object unchanged. The symmetries of an object are closed under composition and inversion, so they form a group, and the group acts on the domain and thereby on the signals defined on it, by $(\pi(g)x)(z) = x(g^{-1}z)$ at a point $z$ of the domain (Section 3.1). A function is invariant when the output does not change under the action, and [[Equivariant networks|equivariant]] when the output is transformed by the action of the same group element as the input. The distinction matters for the architecture: an equivariant layer can be stacked, because its output is a signal on which the group still acts, while an invariant map ends the composition. The second prior is **scale separation**: the domain can be coarsened, and a target that is locally stable can be computed by first resolving local interactions and then propagating them to coarser scales (Section 3.4).

The two priors are turned into an architecture by the blueprint.

![[Geometric deep learning blueprint]]

The three building blocks answer three different requirements. A local equivariant map restricts the value at a point to a neighbourhood of it, and the group convolution implements it with one filter shared across the domain; when the filter has compact support, the layer has a number of parameters that does not grow with the size of the domain; a composition of such maps increases the receptive field without giving up equivariance; a coarsening operator increases it further and supplies the scale separation; and a global invariant map, such as the average over the group, produces the invariant output that a classification task needs (Section 3.5). The survey presents the blueprint as a scheme that the architectures it studies are instances of, and says that its geometric priors are necessary conditions rather than a prescription of one architecture (Section 3.5). Different methods differ in the domain, in the symmetry group, and in how the three building blocks are implemented.

The domains the survey organises the framework around are the "5 Gs": grids, groups, graphs, geodesics and gauges (Section 4). Grids are Euclidean domains with the translation group, and they are the setting of [[Convolutional networks|convolutional networks]]. Groups and homogeneous spaces are domains on which a global symmetry group acts transitively, such as the sphere under rotations. Graphs are domains whose symmetry is the permutation group of the nodes, and whose structure is part of the input rather than fixed in advance. Geodesics and gauges are the structures that remain when the domain is a manifold: a metric that defines distances and parallel transport, and a local choice of reference frame on the tangent bundle (Section 4). The list is a map of the framework's reach rather than a theorem: the same blueprint is applied to each domain with the symmetry and the metric that the domain has.

Exact symmetry is an idealisation, and the framework replaces it by a quantitative version. Real data is only approximately symmetric: a video contains objects that move in different directions, and the group of transformations that preserve the identity of a deformable object is hard to describe (Section 3.3). The survey introduces geometric stability for this case.

![[Geometric stability]]

The definition interpolates between invariance and no constraint: a transformation in the symmetry group has zero cost, so the bound says that the output does not change, while a transformation outside it changes the output in proportion to its cost. The survey states that small deformations do not form a group, because the composition of two $\delta$-isometries is a $2\delta$-isometry, which is why invariance is asked of a subgroup and stability of the transformations around it (Section 3.3). It also argues that a multiscale representation is what makes a function stable to deformation, and that this is the reason for the compositional, coarsening structure of the blueprint (Section 3.4).

No figure of the wiki plots the architectures or the domains this page is about, so the page shows none.

## A worked example

The smallest case that shows how the framework works is the translation group. Take signals on a grid, and let the group be the translations of the grid; a group convolution matches the signal with a translated filter at every translation.

![[A group convolution is equivariant to the group action]]

For the translation group this is the ordinary convolution of a signal with a filter: the filter is used at every position, and the layer has as many parameters as the filter and not as many as a dense linear map. The computation above is the whole reason the architecture works: the action of the group passes through the convolution, so a stack of such layers, each on the index set that the previous one produces, is equivariant at every layer, whatever the filter is. The result is about one layer; it says nothing about how many layers a target needs or what training finds.

The central representation theorem for these architectures is a characterisation. For a network whose layers are indexed by quotient spaces of a compact group, being equivariant and being a [[Group convolutional network (definition)|group convolutional network]] are the same thing.

![[A network is equivariant if and only if its linear layers are group convolutions]]

The forward direction says that a group convolution is equivariant, which is what makes the architecture usable at depth. The converse says that nothing else is: within this class of networks, an equivariant linear layer is a convolution with a filter. The proof of the converse is where representation theory enters, through the decomposition into irreducible representations and Schur's lemma (Appendix E of [[kondor2018generalization]]). Kondor and Trivedi's theorem makes the form of an equivariant linear layer a consequence of the symmetry in this setting, not a design choice.

The group also fixes what the architecture is *not* equivariant to. An ordinary convolutional layer is built for translations, and a rotation of its input does not pass through it.

![[A planar correlation is not equivariant to rotations]]

The computation is the reason for enlarging the group. A fixed filter is not rotation equivariant, because rotating the input and then correlating equals correlating and then rotating only when the filter is rotated back. A network whose filters are replicated at the rotations of a finite group, and whose layers are indexed by that group, is equivariant to the rotations as well; that is what a group convolutional network does ([[cohen2016group]], Section 6). The worked example thus has the shape of every application of the framework: choose the domain, choose the group whose action the target should respect, and the layer is the group convolution for that group.

## What it has explained

### Convolutional networks

A convolutional layer is a local equivariant map for the translation group, a pooling layer is a coarsening operator, and a global pooling layer is an invariant map. [[bronstein2021geometric]] write a vanilla convolutional layer as the composition of an equivariant linear map, a pointwise nonlinearity and a coarsening operator (Section 5.1), which is the blueprint with the three building blocks in the order the architecture uses them. The framework derives the form of the layer from the symmetry: a layer that commutes with the translations is a convolution with a shared filter, and the filter is the only thing the layer learns.

### Graph neural networks and sets

On a graph the symmetry is the permutation group of the nodes, and the domain is part of the input. A [[Graph neural networks|graph neural network]] applies a shared permutation-invariant function to the features of each node and its neighbours, which is a local equivariant map for the permutation group; stacking such layers gives message passing (Section 5.3 of [[bronstein2021geometric]]). The blueprint also covers the two extreme cases. With no edges the graph is a set, and the architecture is [[zaheer2017deep|Deep Sets]]: a shared map applied to each element, a sum, and an output map (Sections 4.1 and 5.4). With a complete graph and attention instead of fixed coefficients, the layer is self-attention, which is the core of a [[Transformers|transformer]]; positional encodings are what restore the order that aggregation over the complete graph ignores (Section 5.4). The survey presents these as instances of one scheme rather than as separate designs, and it says that most of the architectures it studies can be read as a graph neural network with additional geometric structure (Section 5.3).

### Universality within the symmetric class

The constraint that the architecture respect a symmetry does not cost expressivity within the class of continuous equivariant maps, for a compact group; this is the [[Universality of invariant and equivariant networks|universality]] of the architecture.

![[Equivariant networks approximate every continuous equivariant map]]

The construction approximates the target by a one-hidden-layer network and then averages the network over the group; the average is equivariant, and the error on a compact set is controlled by the error of the original network on the symmetrized set. For a finite group the average is a finite sum, so the approximating map is an ordinary network, and for an infinite group it is an integral over the Haar measure, which the source says can be approximated by sampling the group. The result is an existence statement: it says that every continuous equivariant target is within reach, not that training finds the weights, and it gives no bound on the number of units that a given accuracy needs.

### Recurrent networks

The survey also reads [[Recurrent networks|recurrent networks]] through the same lens: it shows a setting in which a simple recurrent network is translation equivariant over a temporal grid, after a refactoring of the input and for a suitable update, and it presents the gated recurrent networks, including the long short-term memory network, as the class that is invariant to time warping (Sections 5.7 and 5.8). This is the same move as in the other domains: the survey treats a recurrent network as a geometric architecture whose symmetry and deformation structure are those of its domain (Section 5.7).

## Where it stops working

- **The symmetry has to be known, and exact symmetry is an idealisation.** The framework starts from a group that the modeller chooses, and the architecture computes only functions that respect that group, so a target that does not respect it is outside the class. Real data is only approximately symmetric, and geometric stability is the framework's response; but the definition needs a cost on transformations, and the survey says that its utility depends on choosing an appropriate one (Section 3.3 of [[bronstein2021geometric]]). The survey also says that deformation stability strengthens the symmetry priors but is not by itself enough to overcome the curse of dimensionality, which is why scale separation is the second prior (Section 3.4).
- **The domain has to be small enough to integrate over.** The group convolution integrates over the domain, and the survey says that convolution on the permutation group of $n$ elements, which as a domain has $n!$ elements, is not feasible in practice, and neither is convolution over the affine group; one works instead with signals on low-dimensional spaces on which the group acts (Section 4.3). The construction is practical when the domain is small or low-dimensional, and a large group is handled by working on a space of that kind on which it acts.
- **The group convolution assumes a homogeneous space.** The filter can be moved to any point of the domain only when the group acts transitively, which is the definition of a homogeneous space (Section 4.3). A domain on which the group does not act transitively is not covered by the construction as stated; the survey relaxes the assumption in its treatment of geodesics and gauges (Sections 4.4 and 4.5).
- **The characterisation is for compact groups and for one group acting on every layer.** The theorem on this page is stated for a compact group and for a network whose layers are quotient spaces of that group; it does not cover a product of groups acting differently on different layers (Remarks of [[A network is equivariant if and only if its linear layers are group convolutions]]). The plane of an ordinary convolutional network is not compact, and the source of the characterisation says its analysis extends to the plane with small modifications as one of a few exceptional non-compact groups (Remarks of the same note).
- **The framework is a design principle, not a theorem about performance.** The blueprint says which functions an architecture can represent, and the representation and approximation theorems are about the function class; neither says how many samples or parameters a given accuracy needs, and the framework does not analyse training. The survey says that optimisation and regularisation techniques are outside its scope (Section 1), and that the statistical benefits of scale separation are left for future work (Section 3.4). The approximation theorem is existential and gives no rate, so universality within the symmetric class is not a claim about sample efficiency.
- **The survey is not a complete account of the field.** The authors say that they do not attempt to summarise all of the existing research on geometric deep learning, and study several well-known architectures in depth instead (Section 1). The instances on this page are the ones the survey develops, and this page does not state what the framework says about architectures outside them.
