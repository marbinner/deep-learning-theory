---
type: paper
title: "Geometric Deep Learning: Grids, Groups, Graphs, Geodesics, and Gauges"
authors: ["Michael M. Bronstein", "Joan Bruna", "Taco Cohen", "Petar Veličković"]
year: 2021
arxiv: "2104.13478"
summary: A book-length survey that derives convolutional, graph, set, transformer and recurrent architectures from one blueprint of symmetry, scale separation and geometric stability.
review: draft
---

## What it shows

- Argues that the curse of dimensionality makes generic high-dimensional learning hopeless, and that the structure of the domain — its symmetry group and its scale separation — is the regularity that a learning architecture should encode (Sections 2 and 3).
- Defines symmetry groups, group actions on signals, and invariant and equivariant functions, and introduces geometric stability, the quantitative version of approximate invariance under deformations (Section 3.1–3.3).
- States the Geometric Deep Learning blueprint: a local equivariant map, a global invariant map and a coarsening operator, composed to give an architecture with the prescribed invariance and stability (Section 3.5).
- Organises domains as the 5 Gs — grids, groups, graphs, geodesics and gauges — and defines group convolution on a homogeneous space, showing that it is equivariant to the group action (Sections 4.1–4.6).
- Reads convolutional networks, group-equivariant CNNs, graph neural networks, Deep Sets, transformers and recurrent networks as instances of the blueprint, with the choice of domain, symmetry group and locality as the parameters (Sections 5.1–5.8).

## Limits

- The text is a survey and a research programme, not a body of theorems: its central object, the blueprint, is a design principle that it illustrates on architectures rather than a theorem about them (Sections 1 and 3.5).
- It does not analyse training or optimisation; the authors say that optimisation and regularisation techniques such as Adam, dropout and batch normalisation are outside its scope (Section 1).
- It says that it does not attempt to summarise all of the existing research on geometric deep learning, and studies several well-known architectures in depth instead (Section 1).
- Some formal results it invokes, such as the characterisation of equivariant linear layers by convolution in the general setting, are stated without proof in the text (Sections 4.2–4.3).
