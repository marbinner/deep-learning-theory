---
type: paper
title: "Git Re-Basin: Merging Models modulo Permutation Symmetries"
authors: [Samuel K. Ainsworth, Jonathan Hayase, Siddhartha Srinivasa]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2209.04836"
summary: Aligns the hidden units of two independently trained networks before averaging them, reports zero-barrier linear mode connectivity after merging, and gives a counterexample to universal connectivity.
review: draft
---

## What it shows

- Gives the permutation action on a multilayer network: permuting the units of a layer and reordering the adjacent weight matrices leaves the function unchanged, so every trained network has an equivalence class of functionally identical weight assignments (Section 2).
- Proposes three ways to choose the permutation that aligns one model to another: activation matching, a linear assignment problem on the activations; weight matching, a sum of bilinear assignment problems solved by coordinate descent; and a straight-through estimator that learns the permutation (Section 3).
- Reports zero-barrier linear mode connectivity on MNIST with all three methods and a 67% decrease of the barrier on ImageNet relative to naive interpolation (Section 5.1), and zero-barrier connectivity between wide ResNet models on CIFAR-10 (Section 5.3).
- Finds that the barrier falls to zero as model width grows, and that thin models did not appear to show linear mode connectivity after matching, which the paper says may be a failure of the matching or may require an invariance other than permutation symmetry (Section 5.3).
- Constructs two perfectly fitting two-hidden-layer ReLU networks on a two-dimensional classification task such that no permutation of units gives linear mode connectivity, and argues that connectivity is a property of SGD solutions rather than of the architecture (Section 4 and Appendix A.6).
- Merges two ResNet models trained on disjoint subsets of CIFAR-100 into one model that beats both inputs on test loss, with better calibration, without retraining (Section 5.4).

## Limits

The evidence is empirical, and the paper lists failure modes: models of insufficient width, models early in training, VGGs on MNIST, some learning-rate and optimizer combinations, and ConvNeXt architectures with few permutation symmetries (Appendix A.1). The counterexample shows that the conjecture must be restricted to solutions that SGD reaches; it does not characterize which solutions those are. The paper offers no theory for why width helps or for when a matching algorithm finds the right permutation, and its ImageNet experiment falls short of zero barrier.
