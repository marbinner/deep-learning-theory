---
type: paper
title: "Identifying Functionally Important Features with End-to-End Sparse Dictionary Learning"
authors: [Dan Braun, Jordan Taylor, Nicholas Goldowsky-Dill, Lee Sharkey]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024), Main Conference Track"
arxiv: "2405.12241"
doi: "10.52202/079017-3408"
summary: Trains sparse autoencoders end-to-end on the Kullback-Leibler divergence between the original model's output and the output with the reconstruction inserted, finding they explain more performance with fewer features.
review: draft
---

## What it shows

- Argues that the mean squared reconstruction error of a locally trained sparse autoencoder need not measure the importance of a feature for the network's performance, since feature splitting lets a large dictionary represent smaller and smaller portions of the dataset, and that much of the causal effect of features on network performance is mediated by the reconstruction residual — everything not explained by the autoencoder — rather than by the autoencoder's features.
- Introduces end-to-end sparse dictionary learning: the original activations are replaced by the autoencoder's reconstruction and the autoencoder is trained on the Kullback-Leibler divergence between the output distribution of the original model and that of the model with the reconstruction passed through the rest of the network, with a sparsity penalty; a variant adds downstream reconstruction losses at later layers to keep the computation pathway close to the original one.
- Finds that for the same level of performance explained — the increase in cross-entropy loss when the reconstruction replaces the original activations — an end-to-end autoencoder requires activating more than twice as few features per datapoint and fewer total features over the dataset as a locally trained one, on GPT2-small and Tinystories-1M.
- Finds that the end-to-end autoencoders have worse reconstruction mean squared error at each layer despite similar output distributions, and that their features are at least as interpretable as those of the locally trained autoencoder by automated interpretability scores.

## Limits

The comparison is on GPT2-small and Tinystories-1M, at the layers the paper studies, and the paper says the gains come at the cost of longer wall-clock training time. The risk that the reconstruction takes a different computational pathway through the network is only partly addressed, by the downstream reconstruction variant, and the features of the pure end-to-end autoencoder differ substantially across training seeds. The paper does not report how the explained performance is distributed over individual tokens or behaviors.