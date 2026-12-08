---
type: result
summary: In the residual stream of a language model, sparse dictionary learning finds directions that are more interpretable than the neuron basis, PCA and ICA, and more causally specific than PCA.
rigor: empirical
provenance: published
source: "[[cunningham2023sparse]]"
locator: "Sections 2, 3.2 and 4"
about: ["[[Superposition]]"]
review: draft
---

A sparse autoencoder reconstructs activation vectors through a single hidden layer with a ReLU and an $\ell_1$ penalty on the hidden activations. Its rows form a dictionary of directions, and each activation is reconstructed from a sparse combination of them.

In the residual stream of Pythia-70M, the dictionary directions have higher automated interpretability scores than the default neuron basis, random directions, PCA and ICA. The improvement is largest in early layers and smallest in the final layer. Patching a smaller number of dictionary features than PCA components reaches a given divergence from the target output on indirect object identification, and some individual dictionary features correspond to a single understandable property, such as apostrophes.

## Method

The autoencoder has a hidden layer whose size is a multiple of the activation dimension, tied encoder and decoder weights, and is trained on 5 to 50 million activation vectors from the Pile for 1 to 3 epochs with Adam. Interpretability is measured automatically: a language model writes an explanation of a feature from its top-activating text, then predicts the feature's activations on other text, and the score is the correlation between the predicted and actual activations. Activation patching edits the residual-stream vector at a layer along a subset of dictionary features, adding the difference between their coefficients in a target run and in the base run.

## Remarks

The dictionaries do not reconstruct the activations exactly; replacing a layer's activations with their reconstruction raises the perplexity of Pythia-70M. The method works best on the residual stream, and on MLP layers many learned features never activate. The evidence is for Pythia-70M and Pythia-410M, not for language models generally.
