---
type: result
summary: In the pipeline of Paulo et al., interpretations of sparse-autoencoder features score higher than interpretations of neurons, and larger autoencoders score higher than smaller ones.
rigor: empirical
provenance: published
source: "[[paulo2024automatically]]"
locator: "Section 4.2, Table A10"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Automated interpretability]]"]
review: draft
---

In the pipeline of [[paulo2024automatically]], where a language model writes a natural-language interpretation of each feature of a sparse autoencoder from the contexts that activate it and a scorer judges the interpretation, the interpretations of sparse-autoencoder features score higher than the interpretations of the neurons of the same models, by a wide margin: in Table A10 the medians are 0.76 and 0.74 for the 131k-feature Gemma 2 9b autoencoder against 0.62 and 0.59 for its top-32 neurons. The autoencoders with more features score higher, and a neuron made sparser by considering only the top $k$ most activated neurons on a given token is more interpretable than an ordinary neuron but still scores below the features. The location of the autoencoder matters little: residual-stream autoencoders score slightly higher than autoencoders trained on MLP outputs.

```quote
We find that SAEs with more features have higher scores, and scores that are significantly higher than those of neurons. Neurons are more interpretable if made sparser by only considering the top $k$ most activated neurons on a given token, but still significantly underperform SAEs in our tests (Table A10). The location of the SAE matters; residual stream SAEs have slightly better scores than ones trained on MLP outputs (Table A10). We also observe that earlier layers have lower overall scores, but that the scores across model depth remain constant after the first few layers (Fig A5).
```

## Method

The pipeline collects the activations of the sparse autoencoders of Gemma 2 9B and Llama 3.1 8B over a 10M-token sample of RedPajama-v2, shows the explainer model (Llama 3.1 70B Instruct) 40 activating contexts of 32 tokens each, and scores each interpretation with fuzzing, detection and embedding scores, with Llama 3.1 70B Instruct as scorer and a 400M-parameter model as the embedder. The comparison with neurons and the effect of the dictionary size and location are in Table A10 of the paper; the testbed of design choices is a set of more than 500 features, each scored on 100 activating and 100 non-activating examples sampled from the deciles of the activation distribution.

## Remarks

- The scores are the paper's own correlational scores (fuzzing, detection, embedding), which measure whether an interpretation lets a scorer tell activating from non-activating contexts; they do not measure whether the feature is used causally by the model.
- The result is about the interpretations the pipeline writes, not about the features themselves: a high score says that the description predicts the activations, and the paper's own examples include output features whose input correlations are hard to state.
- The evidence is for the autoencoders of Gemma 2 9B and Llama 3.1 8B at the widths and layers the paper releases; it does not say that a sparse autoencoder's features are always easier to describe than a neuron's.