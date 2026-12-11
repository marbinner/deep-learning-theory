---
type: paper
title: "Sparse Autoencoders Find Highly Interpretable Features in Language Models"
authors: [Hoagy Cunningham, Aidan Ewart, Logan Riggs, Robert Huben, Lee Sharkey]
year: 2023
venue: "International Conference on Learning Representations (ICLR), 2024; the ICLR record lists the authors as Robert Huben, Hoagy Cunningham, Logan Riggs Smith, Aidan Ewart, Lee Sharkey"
arxiv: "2309.08600"
summary: Trains sparse autoencoders on the internal activations of a language model and finds dictionary directions that are more interpretable and more causally specific than the neuron basis or PCA.
review: draft
---

## What it shows

- Trains a tied-weight autoencoder with a ReLU hidden layer and an $\ell_1$ penalty on the hidden activations to reconstruct the residual stream of Pythia-70M and Pythia-410M.
- Finds that the learned dictionary directions have higher automated interpretability scores than the default neuron basis, random directions, PCA and ICA, especially in early layers.
- Shows that patching a smaller number of dictionary features than PCA components reproduces the indirect-object-identification behaviour, and that some individual dictionary features correspond to a single understandable property.

## Limits

The dictionaries do not reconstruct the activations exactly, and replacing a layer's activations with their reconstruction raises the model's perplexity. The method works best on the residual stream; on MLP layers many learned features never activate. The evidence is for Pythia-70M and Pythia-410M, not for language models generally.
