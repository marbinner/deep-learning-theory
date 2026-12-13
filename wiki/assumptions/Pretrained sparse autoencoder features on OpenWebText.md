---
type: assumption
summary: The features compared are those of pretrained sparse autoencoders trained on the residual stream of the language models, measured on OpenWebText samples.
axis: data
source: "[[lan2024quantifying]]"
locator: "Section 4.1, Datasets"
review: draft
---

The sparse autoencoders compared are pretrained ones of the Pythia, Gemma and Llama families, trained on the residual stream activations of their language models. The Pythia autoencoders are Eleuther's, trained on 8.2 billion tokens of the Pile (Appendix E); the corpora of the Gemma (Gemma Scope) and Llama (SAELens) autoencoders are not stated beyond the models and the residual stream they read. The activations of both models of the Pythia and Gemma pairs are computed on samples of OpenWebText — 30 thousand tokens for the Pythia pair and 22.5 thousand for the Gemma pairs — and the features are paired by the correlation of their activations on these samples; the Llama pair is measured on 10,000 tokens from a dataset the paper does not name.

```quote
We obtain SAE activations using OpenWebText, a dataset that scraps internet content (Gokaslan and Cohen, 2019). We use 100 samples with a max sequence length of 300 for Pythia for a total of 30k tokens, and we use 150 samples with a max sequence length of 150 for Gemma for a total of 22.5k tokens.
```

## Remarks

- The autoencoder training corpora: the paper states that the Pythia autoencoders are Eleuther's, trained on 8.2 billion tokens of the Pile (Appendix E, line 1266); the corpora of the Gemma (Gemma Scope) and Llama (SAELens) autoencoders are not reported beyond the models and the residual stream they read, except in its own appendix experiments, where it trains autoencoders on RedPajama and OpenWebText (Appendix E).
- The condition covers the measurement side of the comparison: the activations on which the features are paired and the top tokens that select the concept subspaces. The training data of the language models themselves is a separate matter and is not reported by the source. The Llama pair's activation dataset is not named (Section 4.2); the condition therefore covers the Pythia and Gemma pairs exactly and the Llama pair only in that its activations come from a small sample.
