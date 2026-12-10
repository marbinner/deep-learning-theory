---
type: paper
title: "Spurious Valleys in Two-layer Neural Network Optimization Landscapes"
authors: ["Luca Venturi", "Afonso S. Bandeira", "Joan Bruna"]
year: 2018
venue: "arXiv preprint"
arxiv: "1802.06384"
summary: "Identifies an intrinsic dimension of an activation that separates two-layer network landscapes with and without spurious valleys."
review: draft
---

## What it shows

- Defines a spurious valley as a path-connected component of a sublevel set of the training
  objective that contains no global minimum (their Definition 1).
- Defines an intrinsic dimension of the activation function, the upper and the lower intrinsic
  dimension, built from the linear space spanned by its filter functions (their Definition 3 for
  the upper, Definition 5 for the lower).
- Proves that when the upper intrinsic dimension of the pair of activation and input is finite and the width is at least it, the loss has no spurious valleys, for any such data distribution and any convex loss (their Theorem 8); for every polynomial activation this holds in particular at width $O(n^{d})$ (their Corollary 10).
- Proves that linear networks with the square loss have no spurious valleys at any width or
  depth (their Theorem 11), and that the quadratic activation has no spurious valleys once the
  width is at least $2n+1$ samples (their Theorem 12).
- Proves that when the intrinsic dimension is infinite, there are data distributions for which
  two-layer networks with the square loss have spurious valleys of arbitrarily bad risk at
  every width (their Theorem 13), in particular for every continuous nonnegative activation
  that is not a polynomial, ReLU included (their Corollary 15).
- Proves that for random initialization on the sphere the spurious valleys are confined to low
  risk levels and are avoided with high probability once the model is overparameterized (their
  Theorem 16).

## Limits

The absence results are about sublevel-set valleys, not about individual local minima: a
valley-free landscape can still contain local minima that are not global, and the theorems say
nothing about whether an algorithm finds the global minimum. The existence results are over
all data distributions of a stated form; they exhibit data for which bad valleys exist, not
data encountered in practice. The positive results require the loss to be convex and the
network to have two layers; the paper gives no statement about deeper networks or non-convex
losses.