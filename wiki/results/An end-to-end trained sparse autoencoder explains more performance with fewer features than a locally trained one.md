---
type: result
summary: An autoencoder trained on the Kullback-Leibler divergence between the original model's output and the output with the reconstruction inserted explains more performance with fewer features per datapoint than a locally trained one.
rigor: empirical
provenance: published
source: "[[braun2024identifying]]"
locator: "Sections 1 and 3.1"
assumes: ["[[Sparse autoencoder]]", "[[Residual stream activations of GPT2-small and Tinystories-1M]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, regime]
about: ["[[Causal cost of reconstruction error]]"]
review: draft
---

For sparse autoencoders trained on the residual stream activations of GPT2-small before attention layer 6 and of Tinystories-1M before the 5th of 8 layers ([[Residual stream activations of GPT2-small and Tinystories-1M]]), replacing the original activations with the autoencoder's reconstruction and training the autoencoder on the Kullback-Leibler divergence between the output distribution of the original model and that of the model with the reconstruction passed through the rest of the network — end-to-end training — makes the autoencoder explain more of the network's performance with fewer features: at the same level of performance explained, the end-to-end autoencoder requires activating more than twice as few features per datapoint, and fewer total features over the dataset, as a locally trained autoencoder that minimizes the reconstruction mean squared error. The end-to-end autoencoders have worse reconstruction mean squared error at each layer despite similar output distributions, so a better downstream effect does not come with a better reconstruction.

```quote
The issue is that the importance of a feature as measured by its effect on MSE may not strongly correlate with how important the feature is for explaining the network's performance. [...] For the same level of performance explained, $\text{SAE}_{\text{local}}$ requires activating more than twice as many features per datapoint compared to $\text{SAE}_{\text{e2e+ds}}$ and $\text{SAE}_{\text{e2e}}$ (Section 3.1).
```

## Method

The locally trained baseline $\text{SAE}_{\text{local}}$ minimizes the reconstruction mean squared error at one layer with an $\ell_1$ sparsity penalty. The end-to-end variants replace the original activations with the autoencoder's reconstruction and train on the Kullback-Leibler divergence between the output distribution of the original model and that of the model with the reconstruction passed through the remaining layers ($\text{SAE}_{\text{e2e}}$), optionally with downstream reconstruction losses at later layers added to keep the computation pathway close to the original one ($\text{SAE}_{\text{e2e+ds}}$). Performance explained is measured as the increase in cross-entropy loss when the reconstruction replaces the original activations on an evaluation set. The comparison is at matched levels of performance explained, on the residual stream activations of GPT2-small before attention layer 6 (with further runs at layers 2, 6 and 10) and of Tinystories-1M before the 5th of 8 layers ([[Residual stream activations of GPT2-small and Tinystories-1M]]).

## Remarks

The statement is about the average explained performance over the evaluation set, not about any individual behavior: the paper does not report how the explained performance is distributed over tokens or behaviors, and it says that a risk of end-to-end training is that the reconstruction takes a different computational pathway through the network while producing a similar output distribution, which the downstream-reconstruction variant only partly addresses. The features of the pure end-to-end autoencoder differ substantially across training seeds. The evidence is for GPT2-small and Tinystories-1M at the layers the paper studies, not for language models generally.