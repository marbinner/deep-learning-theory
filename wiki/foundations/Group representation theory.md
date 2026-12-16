---
type: foundation
summary: "How a symmetry group acts linearly on a vector space and how the action decomposes into irreducible parts, the language of equivariant layers."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A representation of a group is a homomorphism into the invertible linear maps of a vector space, so that every group element acts by a linear map; every representation of a finite group decomposes into irreducibles, uniquely up to isomorphism; and a linear map between irreducibles that commutes with the action is zero or an isomorphism, a multiple of the identity over the complex numbers. These three facts are the language in which the equivariant layers of this wiki are stated: an equivariant linear layer is one that commutes with the action, and by Schur's lemma it carries each isotypic component to the corresponding one and is a fixed map on each block, which is what makes it a group convolution.

**Group representation theory** is the study of groups by the way they act linearly on vector spaces. This wiki uses it in one place above all: to say what an equivariant layer is and why, for a network whose layers are indexed by quotient spaces of the same compact group, the equivariant layers are exactly the group convolutions ([[kondor2018generalization]], Theorem 1). The group is the symmetry of the data — the translations of a grid, the rotations of a sphere, the permutations of the nodes of a graph — and a representation is the way each of its elements acts as a linear map on the vector space the data lives in. The three facts this page states are the ones the rest of the wiki builds on: the definition of the representation itself, the decomposition into irreducibles that every finite-group representation has, and Schur's lemma, which restricts what an equivariant map between irreducibles can be. The pages that use them are [[Geometric deep learning]] and [[Equivariant networks]].

## Definition

The object is a representation: a group acting by linear maps on a vector space.

![[Group representation]]

The action of a product of elements is the composition of the actions, so a representation is a way of writing the group down as matrices; the two forms are the same thing, as [[gibson2025equivariant]] puts it, "a way of writing it down as matrices". The representation need not be faithful: different elements may act by the same map. Two examples carry the wiki's uses. The first is the action of a group on the functions on its set or on a quotient of it, the element moving the argument of the function; it is the representation that [[A group convolution is equivariant to the group action]] and [[A network is equivariant if and only if its linear layers are group convolutions]] are stated for. The second is the action of the rotation group on the fields on the sphere, whose irreducible parts are the spherical harmonics, the setting of the spherical networks that [[esteves2020theoretical]] derives.

The parts of a representation are the subspaces that the action leaves inside themselves.

![[Irreducible representation]]

An irreducible representation is one with no proper invariant subspace: it cannot be split into smaller actions. The irreducibles are the primes of the theory, in the words of [[gibson2025equivariant]]: every representation is built from them, and the question "what are the irreducible representations of this group" is the question the theory answers for each group — the one-dimensional representations $\mathrm{e}^{in\theta}$ of the rotations of the plane ([[esteves2020theoretical]], lines 836–842), the spherical harmonics for the rotations of the sphere (Section 4.4).

## Facts used in this wiki

Two facts turn the definition into a tool. The first is that every representation of a finite group splits into irreducibles.

![[Every representation of a finite group decomposes into irreducibles]]

The decomposition is what makes a representation tractable: a complicated action on a large space is a collection of simple actions on small ones, and a linear map that commutes with the action can be read one summand at a time. The compact counterpart holds for the finite-dimensional unitary representations, into unitary irreducibles ([[esteves2020theoretical]], its remark after Definition 5), which is the form the characterisation of equivariant layers uses.

The second fact says what an equivariant map between irreducibles can be.

![[Schur's lemma restricts a map between irreducible representations to zero or an isomorphism]]

Schur's lemma is the restriction that does the work: in the form [[kondor2018generalization]] uses it, an equivariant map between two irreducibles of a compact group is zero or makes the two representations equivalent — unless the map is the zero map, the two representations are equivalent (Lemma 3) — and an equivariant map of a complex irreducible to itself is a multiple of the identity (Lemma 4). An equivariant linear layer, which is a map that commutes with the action, therefore carries each isotypic component of its input into the corresponding one of its output (Lemma 6), and each of its Fourier components is fixed to right multiplication by a fixed matrix (Lemma 10). This is the step that [[A network is equivariant if and only if its linear layers are group convolutions]] takes in its converse: decompose the layer into isotypic components, each block of it is fixed to right multiplication by a fixed matrix (Lemma 10), and the matrices are assembled into a filter by the inverse Fourier transform (Proposition 2).

## Where it is used

The three facts above are used where the wiki says that a layer respects a symmetry.

- [[Equivariant networks]] and [[Geometric deep learning]] state their architecture in terms of the action of a group on the feature maps; the action is a representation, and the layers are the maps that commute with it.
- [[A network is equivariant if and only if its linear layers are group convolutions]] proves its converse through the isotypic decomposition and Schur's lemma, as its Proof section records: the layer is decomposed into isotypic components, each Fourier component is fixed to right multiplication by a fixed matrix, and the matrices are assembled into a filter.
- [[A group convolution is equivariant to the group action]] and [[Group convolutional network (definition)]] are stated for the representation of the group on functions on its quotient; the equivariance of the convolution is the computation that the representation preserves the inner product and composes.
- [[Continuous equivariant target between representations of a compact group]] assumes the target is a map between representations of a compact group that commutes with the action, the setting in which [[Equivariant networks approximate every continuous equivariant map]] approximates every continuous equivariant target.
- [[Group composition task]] is a task whose input is a pair of elements of a finite group; the group there is finite, and its representation theory is the finite case this page states.

The decomposition and Schur's lemma are the tools [[gibson2025equivariant]] uses to decompose the layers of an equivariant network into simple representations over the reals and to read the network as a filtration generalizing Fourier series; the paper's own account of what is new is its explanation of the importance of permutation representations (Theorem 2E.7), its approach of decomposing into simple representations and considering piecewise linear maps, and its classification of such maps by normal subgroups (Theorem 2H.3). Its setting is finite groups on finite-dimensional real vector spaces, and its Theorem 2E.7 says that for a piecewise linear activation that is not odd there exists a basis of a $G$-representation in which the componentwise piecewise linear map is $G$-equivariant exactly when the representation is equivalent to a permutation representation, with its Remark 2E.8 recording that the finiteness of $G$ cannot be dropped.

No figure of this wiki plots the decomposition of a representation or the action of an equivariant layer on it, so the page shows none.