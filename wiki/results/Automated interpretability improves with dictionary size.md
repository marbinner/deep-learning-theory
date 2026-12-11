---
type: result
summary: On the Gemma-2-2B suite, the automated interpretability score and loss recovered generally increase as the dictionary grows from 4k to 65k latents, across all architectures.
rigor: empirical
provenance: published
source: "[[karvonen2025saebench]]"
locator: "Section 4.2"
assumes: ["[[Residual stream activations of Gemma-2-2B]]", "[[Next-token prediction on text]]", "[[Sparse autoencoders are trained with a sparsity penalty]]", "[[The decoder is initialized to the transpose of the encoder]]"]
unreported: [regime]
architectures: ["[[Transformers]]"]
about: ["[[Automated interpretability]]", "[[Evaluating sparse autoencoders]]"]
review: draft
---

As the dictionary of a sparse autoencoder grows from 4k to 16k to 65k latents, the automated interpretability score and the loss recovered generally increase across all architectures of the Gemma-2-2B suite, which the benchmark reads as suggesting that larger dictionaries give both better reconstruction and more interpretable individual latents. The Matryoshka architecture shows positive scaling behavior on the feature-disentanglement metrics, where most other architectures show the opposite.

```quote
Both Automated Interpretability scores and Loss Recovered generally increase with dictionary size across all architectures, suggesting that larger dictionaries enable both better reconstruction and more interpretable individual latents.
```

## Method

The suite is the one of [[The sparsity-fidelity frontier does not reliably indicate sparse autoencoder performance on downstream tasks]]: over 200 sparse autoencoders of seven architectures at widths of 4k, 16k and 65k latents, trained on the Pile and evaluated on the residual stream of Gemma-2-2B at layer 12, one of the two models of the suite, the other being Pythia-160M at layer 8; the paper leads with Gemma-2-2B because its supervised metrics are stronger there. The autoencoders are trained with a fixed number of steps rather than a fixed compute budget — 500M tokens, batch size 2,048, learning rate $3\times10^{-4}$ with a 1,000-step warmup and decay over the last 20% of training — so the FLOPs grow with the dictionary size, and the comparison is of autoencoders trained on the same amount of data. The interpretability score is the [[Automated interpretability score]], evaluated with gpt-4o-mini as judge on 1,000 non-dead latents per autoencoder. The scaling averages in the paper's Figure 3 are over the $L_0$ range between 40 and 200.

## Remarks

- Because the paper scales at fixed steps, the FLOPs grow with the dictionary size, so the comparison is of autoencoders trained on the same amount of data rather than the same compute.
- The trend is reported for the Gemma-2-2B suite; the paper also evaluates Gemma-Scope autoencoders at widths up to 1M, where the supervised metrics behave differently, and notes that clearer differentiation between architectures appears at larger widths.
