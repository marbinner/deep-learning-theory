---
type: result
summary: Sparse autoencoder directions in the residual stream of the Pythia language models are more interpretable than the neuron basis, PCA and ICA, and patching them reproduces indirect object identification with fewer patches than PCA.
rigor: empirical
provenance: published
source: "[[cunningham2023sparse]]"
locator: "Sections 2, 3.2 and 4"
models: []
architectures: ["[[Transformers]]"]
about: ["[[Superposition]]"]
review: draft
---

A sparse autoencoder reconstructs activation vectors through a single hidden layer with a ReLU and an $\ell_1$ penalty on the hidden activations. Its rows form a dictionary of directions, and each activation is reconstructed from a sparse combination of them.

In the residual stream of the Pythia language models, the dictionary directions have higher automated interpretability scores than the default neuron basis, random directions, PCA and ICA, measured with the top-and-random protocol on dictionaries of 150 features each, trained for 10 epochs with a sparsity coefficient of 0.00086 and a dictionary-size ratio $R=2$ (the paper's `alpha`, its $R$). The improvement is largest in early layers and smallest in the final layer. On layer 11 of the residual stream of Pythia-410M, patching a smaller number of dictionary features than PCA components reaches a given divergence from the target output on indirect object identification; the same procedure is run on layers 3, 7, 15, 19 and 23 as well. Some individual dictionary features correspond to a single understandable property, such as apostrophes.

```quote
Figure 2 shows that our dictionary features are far more interpretable by this measure than dictionary features found by comparable techniques. We find that the strength of this effect declines as we move through the model, being comparable to ICA in layer 4 and showing minimal improvement in the final layer. [...] We do this via activation patching, a form of causal mediation analysis (Vig et al., 2020), through which we edit the model’s internal activations along the directions indicated by our dictionary features and measure the changes to the model’s outputs. We find that our dictionary features require fewer patches to reach a given level of KL divergence on the task studied than comparable decompositions (Figure 3). [...] We find dictionary features that only activate on apostrophes (Figure 4); periods; the token “ the”; and newline characters.
```

## Method

The autoencoder has a hidden layer whose size is $R$ times the activation dimension, with $R$ a hyperparameter, tied encoder and decoder weights, and is trained on 5 to 50 million activation vectors from the Pile for 1 to 3 epochs with Adam. Interpretability is measured automatically: a language model writes an explanation of a feature from its top-activating text, then predicts the feature's activations on other text, and the score is the correlation between the predicted and actual activations. Activation patching edits the residual-stream vector at a layer along a subset of dictionary features, adding the difference between their coefficients in a target run and in the base run.

## Remarks

The dictionaries do not reconstruct the activations exactly; replacing a layer's activations with their reconstruction raises the perplexity of Pythia-70M. The current training pipeline is best suited to the residual stream and cannot robustly learn overcomplete bases in the intermediate MLP layers; on the MLP sublayer it still finds features more interpretable than the neurons, but also learns many dead features that never activate across the corpus. The interpretability scores are measured on the residual streams of the models the paper studies, Pythia-70M and Pythia-410M, and the patching experiment is for Pythia-410M alone; the evidence is for these two models, not for language models generally.
