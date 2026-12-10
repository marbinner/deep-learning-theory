---
type: paper
title: "Not All Language Model Features Are One-Dimensionally Linear"
authors: [Joshua Engels, Eric J. Michaud, Isaac Liao, Wes Gurnee, Max Tegmark]
year: 2025
venue: "International Conference on Learning Representations (ICLR), 2025"
arxiv: "2405.14860"
summary: Defines irreducible multi-dimensional features, finds circular features for days, months and years in GPT-2 and for days and months in Mistral 7B with sparse autoencoders, and shows by intervention that Mistral 7B and Llama 3 8B use them.
review: draft
---

## What it shows

- Defines a feature as a function from inputs to a low-dimensional vector, and calls it irreducible when no rotation or translation makes it a product of independent parts or a mixture with a lower-dimensional part.
- Gives a scalable test for irreducible features from the separability index and the mixture index, and uses sparse autoencoders and clustering of their dictionary elements to find candidate features.
- Finds irreducible two-dimensional circular features in GPT-2 and Mistral 7B: in GPT-2, days of the week, months of the year and years of the twentieth century are arranged in order around a circle; in Mistral 7B, days of the week and months of the year are.
- Shows that Mistral 7B and Llama 3 8B use the circular representation of the day or month to answer calendar questions, and that intervening on the circular subspace changes their answers.
- Generalises the superposition hypothesis to low-dimensional subspaces: hidden states are a sparse sum of irreducible features, each multiplied by a matrix whose columns span its subspace.

## Limits

The paper studies GPT-2 and Mistral 7B with sparse autoencoders trained on selected layers, and Mistral 7B and Llama 3 8B in its calendar-arithmetic and intervention experiments. It finds few interpretable multi-dimensional features beyond the circular ones. Its definitions of irreducible features are statistical and are relaxed to the separability and mixture indices, which give a degree of reducibility rather than a yes-or-no answer. The paper says that it is unclear whether the multi-dimensional superposition hypothesis is the best description of the representations models use, and that the results are preliminary evidence for it.
