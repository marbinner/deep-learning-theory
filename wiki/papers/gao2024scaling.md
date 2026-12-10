---
type: paper
title: "Scaling and evaluating sparse autoencoders"
authors: [Leo Gao, Tom Dupré la Tour, Henk Tillman, Gabriel Goh, Rajan Troll, Alec Radford, Ilya Sutskever, Jan Leike, Jeffrey Wu]
year: 2024
venue: arXiv preprint
arxiv: "2406.04093"
summary: Trains k-sparse autoencoders up to 16 million latents on GPT-4 activations, finds power-law scaling of reconstruction error with dictionary size and sparsity, and introduces metrics of feature quality that improve with dictionary size.
review: draft
---

## What it shows

- Replaces the L1 penalty of the earlier ReLU autoencoders with a TopK activation that keeps the $k$ largest latents, which removes the activation shrinkage of the L1 penalty and improves the reconstruction-sparsity frontier.
- Finds a joint power law for the reconstruction error in the number of latents and the number of active latents, and finds that larger subject models require more latents for the same reconstruction error.
- Introduces metrics of latent quality — downstream loss, probe loss, explanation precision and recall, and the sparsity of ablation effects — and finds that larger autoencoders generally improve on them.
- Trains a 16-million-latent autoencoder on GPT-4 activations for 40 billion tokens.

## Limits

The scaling laws are fitted to the models and sparsity levels the paper trains, and the paper notes that they break as $k$ approaches the activation dimension. The paper reports that a large fraction of the random activations of features it finds in GPT-4 are not adequately monosemantic, and that its explanation metric is cheap and captures only simple $n$-gram patterns.