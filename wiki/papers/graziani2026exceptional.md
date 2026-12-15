---
type: paper
title: "Exceptional Singularities in Polynomial Neural Networks"
authors: [Giacomo Graziani]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.18440"
summary: "Shows that polynomial neural networks can have singular points of the neurovariety realized by full parameters outside the architectural degeneration locus, and classifies their possible sources."
review: draft
---

## What it shows

- Defines the exceptional locus of an algebraic network as the singular points of its neurovariety that are realized by a full parameter, outside the closure of functions realized by non-full parameters (Definition 2.1); see [[Exceptional singularity]].
- For algebraic networks satisfying the smooth reduced quotient condition, every singular point lies in the union of the architectural degeneration locus, cusps, nodes and points of non-properness (Theorem 2.7), so every exceptional singularity is a cusp, a node or a point of non-properness (Corollary 2.8).
- Constructs a fully connected network over the complex numbers with widths two, two, two, two and activation degrees two, two, together with a point in the ambient space whose fiber consists of three orbits of full parameters and which is a singular point outside the architectural degeneration locus (Section 3); see [[A three-layer quadratic network has an exceptional singularity]].
- Gives a general construction of three full parameters with the same image for fully connected networks with a quadratic block (Construction 4.2, Theorem 4.4), verified on nineteen architectures (Remark 4.5), and identifies properness failure as a source of exceptional singularities.

## Limits

- The classification of exceptional singularities requires the condition that the full locus be non-empty and contained in the smooth locus of the parameter space; consequences for general architectures are partial.
- The general construction in Theorem 4.4 is conditional on a tangent-image dimension inequality, verified computationally for nineteen architectures but not proved in general (Problem 1).
- The paper states that whether exceptional singularities are critically exposed, and for which datasets, is not addressed; all examples of exceptional singularities in the paper are nodes.
