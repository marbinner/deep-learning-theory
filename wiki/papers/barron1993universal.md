---
type: paper
title: "Universal approximation bounds for superpositions of a sigmoidal function"
authors: ["Andrew R. Barron"]
year: 1993
venue: "IEEE Transactions on Information Theory"
doi: 10.1109/18.256500
summary: "Bounds the integrated squared error of a one-layer sigmoidal network by a constant over the number of nodes, for targets whose Fourier transform has a finite first moment, and gives a lower bound for expansions with fixed basis functions."
review: draft
---

## What it shows

- **Proposition 1.** For a function with finite Barron norm, every sigmoidal activation and every probability measure on a ball of radius `r`, there is a one-layer network with `n` nodes whose integrated squared error over the ball is at most a constant, the square of twice `r` times the Barron norm, divided by `n`.
- **Theorem 1.** The same conclusion for the more general class of functions whose Barron norm is finite on the bounded set, with the coefficients of the network bounded in absolute value by twice the Barron norm.
- **Lemma 1.** If a point of a Hilbert space is in the closure of the convex hull of a set of points with norms of at most `b`, then for every `n` some convex combination of `n` points of the set has a squared distance of at most `c/n` from it, for each number `c` larger than `b` squared minus the squared norm of the point. The paper attributes this to Maurey, as reported by Pisier.
- **A lower bound.** For series expansions with `n` terms in which only the coefficients of a fixed basis are adjusted, the integrated squared error cannot be made smaller than order `n^{-2/d}` uniformly for functions with the same smoothness, where `d` is the input dimension.

## Limits

- The error is the integrated squared error of a network chosen after the target; the paper does not say that training finds the network or that the bound holds for a trained one.
- The hypothesis is a finite first moment of the magnitude distribution of the Fourier transform, which is stronger than continuity. A merely continuous target need not satisfy it.
- The rate is for one hidden layer. The paper does not compare it with what a deeper network achieves.
