---
type: paper
title: "Theoretical Aspects of Group Equivariant Neural Networks"
authors: ["Carlos Esteves"]
year: 2020
arxiv: "2004.05154"
summary: An exposition of group representation theory, integration and convolution on groups, applied to Spherical CNNs, Clebsch-Gordan networks and 3D steerable CNNs, with the two theoretical results of Kondor and Trivedi and of Cohen et al.
review: draft
---

> [!notation]
> - $\mathrm{SO}$ — the special orthogonal group: the group of rotations of a Euclidean space, written with the dimension in braces, as in $\mathrm{SO}(3)$ for the rotations of three-dimensional space.
> - $\mathrm{SE}$ — the special Euclidean group: the group of rigid motions, a rotation together with a translation, written with the dimension in braces, as in $\mathrm{SE}(2)$ for the rigid motions of the plane.
> - $\mathrm{SL}$ — the special linear group: the group of square matrices with determinant one, written with the size in braces, as in $\mathrm{SL}(2,\mathbb{C})$.
> - $\mathrm{SU}$ — the special unitary group: the group of unitary matrices with determinant one, written with the size in braces, as in $\mathrm{SU}(2)$.
> - $\mathbb{C}$ — the complex numbers.

## What it shows

- Defines the objects of group representation theory the equivariant-network literature uses: representations, subrepresentations and irreducibility (Definitions 4 and 5), Maschke's theorem and its compact counterpart, G-maps (Definition 6) and Schur's lemma (Theorem 1), all in Section 2.
- Builds the integration machinery for compact and locally compact groups — Haar measure, Peter–Weyl — and defines convolution and cross-correlation of functions on a group (Sections 3 and 4).
- Derives the irreducible representations of $\mathrm{SL}(2,\mathbb{C})$, $\mathrm{SU}(2)$ and $\mathrm{SO}(3)$ used by the spherical networks, with the spherical harmonics as the basis of the irreducible representations of $\mathrm{SO}(3)$ (Section 4.4), and applies them to Spherical CNNs, Clebsch-Gordan networks and 3D steerable CNNs (Section 5).
- Discusses the two theoretical results of Kondor and Trivedi and of Cohen et al. that characterize group-equivariant networks as convolutional ones (Sections 6 and 8).

## Limits

- The paper is an exposition: it states the representation theory and the theorems of the other papers, and its own contribution is the derivation of the $\mathrm{SL}(2,\mathbb{C})$, $\mathrm{SU}(2)$ and $\mathrm{SO}(3)$ representations (Section 4.4) and their application to the three network families. It introduces no new theoretical or practical results (line 112).
- It is an arXiv preprint with no journal reference or DOI on arXiv; the venue is left empty.
- The characterizations of equivariant networks are those of Kondor and Trivedi and of Cohen et al., stated in the paper's Sections 6 and 8; the paper does not prove them.