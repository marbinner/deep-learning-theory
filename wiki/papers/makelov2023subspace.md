---
type: paper
title: "Is This the Subspace You Are Looking for? An Interpretability Illusion for Subspace Activation Patching"
authors: [Aleksandar Makelov, Georg Lange, Neel Nanda]
year: 2023
venue: "NeurIPS 2023 Workshop on Attributing Model Behavior at Scale"
arxiv: "2311.17030"
summary: Shows that subspace activation patching can create the feature it appears to find, because a direction that distinguishes two inputs but is causally disconnected can be combined with a dormant direction that steers the output.
review: draft
---

## What it shows

- Defines **subspace activation patching**: replacing the projection of a component's activation on a subspace with its projection on the same subspace from another input, and leaving the orthogonal complement unchanged.
- Shows that a patched direction can have a causal effect although the component does not carry the feature: the patched activation is changed along the whole direction, so a part that distinguishes the two inputs can switch on a part that steers the output but is normally constant.
- Constructs a three-unit linear network that computes the identity, in which one hidden direction is causally disconnected from the output, one is dormant — constant on the data but able to move the output when set — and one carries the signal; patching along the sum of the first two has the same effect as patching along the third.
- Finds the illusion in GPT-2 small on the indirect object identification task: distributed alignment search finds a 1-dimensional subspace in the layer-8 MLP that shifts the name-position signal (fractional logit-difference decrease 46.7%), although patching the whole MLP layer moves it the other way (−8%), and removing the component of the subspace in the kernel of the MLP's output projection cuts the effect to 13.5%.
- Contrasts this with a faithful direction found at the same layer in the residual stream (140.7%), whose effect survives the same ablations.
- Explains, by the same mechanism, why rank-1 model editing can work on weights where the fact is not stored, and argues that every MLP layer on a path between two communicating components is likely to contain such a subspace.

## Limits

The empirical cases are two settings, the IOI task in GPT-2 small and factual recall in GPT2-XL; the subspaces are found by distributed alignment search, with a direction taken from the gradient of the name movers' attention scores as a comparison in the IOI case. The argument that the illusion is prevalent is an argument, not a measurement. The paper's own test for the illusion — splitting the direction into its part in the kernel of the output projection and the rest — presupposes that the patched component is an MLP layer with a down-projection. The authors report that the effect also appears for 100-dimensional subspaces, and they recommend validating a subspace by mechanistic experiments beyond its end-to-end causal effect.
