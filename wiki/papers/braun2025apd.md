---
type: paper
title: "Interpretability in Parameter Space: Minimizing Mechanistic Description Length with Attribution-based Parameter Decomposition"
authors: [Dan Braun, Lucius Bushnaq, Stefan Heimersheim, Jake Mendel, Lee Sharkey]
year: 2025
venue: arXiv preprint
arxiv: "2501.14926"
summary: Introduces Attribution-based Parameter Decomposition (APD), which decomposes a network's parameters into components trained to be faithful, minimal and simple, and recovers ground-truth mechanisms in three toy models.
review: draft
---

## What it shows

- Proposes decomposing the parameters of a trained network itself, rather than its activations: the weights are flattened into one parameter vector and decomposed into a sum of parameter components, each of which spans every layer and is optimized with three losses.
- Names three properties an ideal mechanistic decomposition should have, motivated by the minimum description length principle: **faithfulness** (the components sum to the parameters of the original network), **minimality** (as few components as possible are needed to replicate the network's behaviour on its training distribution) and **simplicity** (each component involves as little computational machinery as possible).
- Optimizes the three properties with an attribution step and two training steps: gradient attributions estimate the causal importance of each component on a datapoint; the top-$k$ most attributed components are summed into a sparse forward pass trained to match the target model's output (minimality); and a Schatten-$p$ penalty on the singular values of the active components' weight matrices (simplicity) pushes each component towards low rank.
- Defines parameter space as the space in which mechanisms live, because it spans the same functional range as the target network, accommodates mechanisms that are not aligned with the basis and that span neurons, heads and layers, computations in superposition and multidimensional mechanisms; the target network's parameter vector does everything the network does and the zero vector is a null mechanism, so vectors in between are candidates for individual mechanisms.
- Decomposes Elhage et al. (2022)'s toy model of superposition and finds components that correspond to the rank-one matrices that carry one column of the embedding matrix of the model, one per input feature: the mean max cosine similarity is $\approx 1$ and the mean L2 ratio is below $1$, about $0.9$ in both the $5$-feature $2$-dimension and $40$-feature $10$-dimension settings, a shrinkage reminiscent of feature shrinkage in sparse autoencoders.
- Introduces a toy model of compressed computation, a residual MLP with a width-$50$ layer trained to compute $100$ piecewise-linear functions of its $100$ input features, and finds that APD learns a parameter component per input feature even though the computations share neurons; ablating the components that are not responsible for the active input barely changes the output, while ablating the responsible ones raises the loss a lot.
- Notes that the components imply an overcomplete basis of the activation space they act on, even though they do not form an overcomplete basis of parameter space, and that the components "read" along the directions with activations and "project" along directions with downstream causal effects.

## Limits

The experiments are toy models with known ground-truth mechanisms: a toy model of superposition, one of compressed computation and one of cross-layer distributed representations, and the paper says challenges remain before APD can be applied to real-world models, including computational efficiency, robustness to hyperparameters and more robust attribution methods. The components are shrunk relative to the target weights (ML2R about $0.9$), and in the compressed-computation setting some components partially represent secondary input feature computations. The attributions are gradient attributions, an approximation of the exact causal importance that would need one forward pass per combination of ablations. Biases are not decomposed.