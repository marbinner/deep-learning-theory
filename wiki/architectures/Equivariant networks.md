---
type: architecture
summary: Architectures whose layers commute with the action of a symmetry group of the data, so that a transformation of the input transforms every activation in the same way.
home: "[[Architectures]]"
prerequisites: ["[[Group convolutional network (definition)]]"]
review: draft
---

> [!claim]
> An equivariant network builds a symmetry of the data into its layers: transforming the input transforms every activation in the same way, and for a compact group the linear layers that do this are exactly the group convolutions.

An **equivariant network** is a network whose layers commute with the action of a group on its inputs. The group is chosen from the data: translations and rotations of an image, permutations of the vertices of a graph. A layer that commutes with the action uses one filter at every point of the space it acts on, and this sharing is what makes a convolutional layer smaller than a dense one ([[kondor2018generalization]], Section 3). By the definition, the activation of every layer transforms by the action chosen for that layer's index set, which may be a different representation from the action on the input.

The idea sits between two others. It is a constraint on the function class, like a norm or a budget on the weights, and it is a statement about the data, like an assumption that the target is invariant. The theory on this page says what the constraint is, what it costs in expressivity, and what it buys: [[kondor2018generalization]] characterizes the equivariant linear layers, and [[yarotsky2022universal]] shows that the resulting networks can approximate every continuous equivariant map.

## Definition

The basic object is a network whose activations transform together with its input.

![[Equivariant network (definition)]]

This is a property of the function that the network computes, not of its weights. The architecture that has it by construction is the group convolutional network: its layers are indexed by the group, or by a quotient of it, and each linear layer convolves the lifts of the activation and of a filter to the group.

![[Group convolutional network (definition)]]

An ordinary convolutional network is the case of the translation group of the plane, with the trivial subgroup at every layer. The group need not be abelian, and the index sets of the layers need not be the group itself: pooling over the cosets of a subgroup replaces the group by a quotient of it and keeps equivariance to the whole group, while subsampling on a subgroup leaves the feature map equivariant to the subgroup only ([[cohen2016group]], Section 6.3).

## What its structure assumes

The architecture assumes that the target has the symmetry, that is, that it is a continuous equivariant map as in [[Continuous equivariant target between representations of a compact group]]. By the definition, every function an equivariant network computes is equivariant to the group, so the class of functions it can represent is a class of equivariant maps; a target that is not equivariant lies outside it. The approximation theorem of [[yarotsky2022universal]] is stated for exactly that class, a continuous equivariant map between finite-dimensional representations of a compact group.

The second assumption is about which group. An ordinary convolutional layer is built for translations, and the next result is the computation that shows what a rotation does to it ([[cohen2016group]]).

![[A planar correlation is not equivariant to rotations]]

This is the reason for the group construction. A convolutional network whose filters are replicated at the rotations of a finite group, and whose layers are indexed by that group, is equivariant to the rotations as well, and that is what a group convolutional network does ([[cohen2016group]], Section 6).

The third assumption is compactness. The characterization below is stated for a compact group, and the plane on which an ordinary convolutional network lives is not compact; [[kondor2018generalization]] notes that the plane is not compact and that its analysis extends to it, with small modifications, as one of a few exceptional non-compact groups, and [[yarotsky2022universal]] proves its convolutional results for the group of translations only in the limit of an unbounded domain and vanishing grid spacing.

## Theory specific to it

The central result of [[kondor2018generalization]] says that, for a network whose layers are indexed by quotient spaces of a compact group, being equivariant and being a group convolutional network are the same thing.

![[A network is equivariant if and only if its linear layers are group convolutions]]

Both directions matter. The forward direction says that a group convolution is equivariant, which is what makes the architecture usable: a network built from such layers is equivariant at every depth. The converse says that nothing else is: any equivariant linear layer of this form is a convolution with a filter, so within this class weight sharing is not one design choice among equivariant options but the form that every equivariant linear layer takes. The converse is where the representation theory enters, through Schur's lemma (Appendix E of [[kondor2018generalization]]).

The second result, of [[yarotsky2022universal]], says that the constraint costs no expressivity: within the class of equivariant maps, the networks are dense.

![[Equivariant networks approximate every continuous equivariant map]]

The construction is a group average of a one-hidden-layer network: approximate the target by a network, then average the network over the group. The average is equivariant, and the error on the compact set is bounded by the error of the original network on the symmetrized set, up to the largest operator norm of the representation. For a finite group the average is a finite sum, so the approximating map is an ordinary network; for an infinite group it is an integral over the Haar measure, which [[yarotsky2022universal]] says can be approximated by sampling the group.

The general question of which symmetric functions an architecture can represent is [[Universality of invariant and equivariant networks]]. Together the two results on this page describe the architecture completely in one respect and not at all in another. They say which functions the layers can compute and that every equivariant target is within reach; neither says how many parameters a given accuracy needs, and neither says anything about training.

The framework covers more than images. [[kondor2018generalization]] gives rotation-equivariant networks and spherical CNNs as instances, and shows that a message passing network on a graph can be viewed as a group convolutional network for the symmetric group acting on the vertices: a receptive field of $k$ vertices is a point of the quotient space of the symmetric group by the subgroup that fixes it, and the layers of the network are convolutions on that quotient space (Section 6.3). That is the sense in which [[Graph neural networks]] are equivariant architectures.

## Open questions

The theorems on this page are about representation. Neither says whether training finds an equivariant network that fits the data, and neither bounds the number of samples that a built-in symmetry saves; the second is the subject of [[Sample complexity of invariance]].

The approximation theorem gives no rate. It says that some equivariant network is within $\varepsilon$ of the target on a compact set, and it does not bound the width or the depth that this needs, nor the number of points at which the group average must be sampled for an infinite group.

The characterization is stated for compact groups. For the translation group of the plane, which is not compact, [[yarotsky2022universal]] proves its convolutional results only in a limit, and neither paper states a characterization of the equivariant linear layers for a general non-compact group.

A target need not be exactly equivariant. What an architecture that assumes the symmetry does when the symmetry holds only approximately is not settled by the results here; [[Data augmentation theory]] treats augmentation, which imposes a symmetry on the training data rather than on the layers.
