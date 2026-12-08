---
type: paper
title: "Toy Models of Superposition"
authors: [Nelson Elhage, Tristan Hume, Catherine Olsson, Nicholas Schiefer, Tom Henighan, Shauna Kravec, Zac Hatfield-Dodds, Robert Lasenby, Dawn Drain, Carol Chen, Roger Grosse, Sam McCandlish, Jared Kaplan, Dario Amodei, Martin Wattenberg, Christopher Olah]
year: 2022
venue: Transformer Circuits Thread, 2022
arxiv: "2209.10652"
summary: Trains small ReLU networks on synthetic sparse features and shows that they store more features than they have dimensions, in a phase change with a characteristic geometry.
review: draft
---

## What it shows

- Defines superposition as a linear representation in which there are more features than dimensions, so that feature directions are not all orthogonal.
- Trains a ReLU output model on synthetic data with independent features that are zero with a fixed probability and otherwise uniform on an interval, and observes superposition once the features are sparse enough.
- Reports a phase change between ignoring a feature, storing it in superposition and giving it a dimension of its own, in an empirical phase diagram and in a closed-form two-feature one-dimension model.
- Finds that, when features have equal importance and sparsity, their fractional dimensionality clusters at values associated with uniform polytopes: antipodal pairs, triangles, tetrahedra, pentagons and square antiprisms.
- Shows that a model can compute the absolute value of sparse features while those features are in superposition, and reports that vulnerability to adversarial examples of bounded Euclidean norm grows as superposition forms.

## Limits

The results are experiments on small ReLU networks trained on synthetic data, together with a closed-form analysis of a two-feature one-dimension special case. The authors say that it is unclear what generalizes to real networks: they expect superposition and the contrast between monosemantic and polysemantic neurons to generalize more readily than the geometry and the learning dynamics, which they call much more uncertain.
