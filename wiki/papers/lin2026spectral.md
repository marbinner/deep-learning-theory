---
type: paper
title: "Spectral Re-Basin for Aligning Neural Weights"
authors: [Ya-Wei Eileen Lin, Thomas Dagès, Daniel Herbst, Daniel Cremers, Stefanie Jegelka]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.10330"
summary: Aligns the weights of two networks through the spectral geometry of neuron graphs, bounds the linear-path loss barrier by the alignment residual and the curvature along the segment, and lowers the barriers of mismatched-width networks.
review: draft
---

## What it shows

- Represents each hidden layer as a graph of neurons built from its weights or its activations, with the graph Laplacian as the graph shift operator, and defines graph functional symmetries as the orthogonal transformations that commute with it and graph functional alignments as the maps — not necessarily square or orthogonal — that intertwine the shift operators of two layers, `Δ^B T = T Δ^A` (Definitions 2 and 3). The graph functional symmetries contain the graph automorphisms, and hence the structure-preserving hidden-unit permutations, as a special case, so the framework contains permutation matching and extends it to non-bijective correspondences.
- Shows that an intertwining map is a spectral constraint: in the eigenbases of the two graph shift operators it couples only modes whose eigenvalues agree, and the alignment residual decomposes as a weighted sum over pairs of modes, with weight the squared difference of the two eigenvalues (Proposition 4).
- Bounds the distance between the rebased weights of one network and the weights of the other by a projection term plus the layerwise alignment residual times the pseudoinverse norm of the map of the layer below (Proposition 5), and then bounds the linear-path loss barrier between the two networks by an eighth of a bound on the Hessian along the segment times the sum of the squared layerwise deviations (Proposition 6).
- Constructs a one-hidden-layer ReLU network family in which one function has a continuum of factorizations indexed by an angle, and no permutation of the hidden units matches any two of them except at the ends of the family, so interpolation between matched models generically leaves the set of parameterizations of the function and can incur a barrier at angles in between (Example 1).
- Reports experiments in which spectral re-basin reaches or approaches the endpoint accuracy for VGG11 and ResNet20 models of identical and mismatched widths trained with a CLIP-style loss, and the lowest midpoint test loss barriers among the compared methods for asymmetric W-Asym networks of different widths on CIFAR-10 and ogbn-arXiv, while staying competitive on MNIST, where permutation matching is excluded because the symmetries are broken (Section 5).

## Limits

The barrier bound needs a bound on the Hessian of the loss along the interpolation segment; the paper notes that for ReLU and other nonsmooth activations the loss is only piecewise smooth and that a nonsmooth extension is not claimed, and that a one-sided bound on the negative curvature along the segment is the sharper condition (Appendix E.4). Propositions 5 and 6 are stated for the full graph spectrum, while the experiments use a truncated one; Appendix E.4 gives the truncation-aware decomposition of the residual that Prop. 5 uses, and for Prop. 6 the one-sided curvature condition along the segment. The framework does not address depth mismatch, its dense or rectangular maps are not exact parameter symmetries of a nonlinear network in the sense of permutations, and the activation-based variant is data dependent: correspondences estimated on a finite alignment set may deteriorate on distribution-shifted inputs (Section 6).