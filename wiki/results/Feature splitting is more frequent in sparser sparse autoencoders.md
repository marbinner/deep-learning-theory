---
type: result
summary: Across the Gemma Scope 16k and 65k sparse autoencoders of Gemma-2-2B, the mean number of feature splits per letter is higher for dictionaries with fewer active latents.
rigor: empirical
provenance: published
source: "[[chanin2024absorption]]"
locator: "Section 5.3, Figure 8(b)"
shows: ["[[Feature splitting]]"]
assumes: ["[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Gemma-2-2B residual stream (definition)]]"]
unreported: [algorithm, initialization]
architectures: ["[[Transformers]]"]
about: ["[[Feature splitting and absorption]]"]
review: draft
---

In the Gemma Scope sparse autoencoders of width 16k and 65k on the residual stream of Gemma-2-2B, the source plots the mean number of [[Feature splitting|feature splits]] per letter on the first-letter spelling task against the average number of active latents, L0. The mean number of splits is higher for dictionaries with fewer active latents, that is, with higher sparsity.

```quote
(b) Mean number of feature splits per letter on the first-letter spelling task by L0. Feature splitting occurs more frequently with higher sparsity.
```

## Method

The dictionaries are the Gemma Scope residual-stream sparse autoencoders of Gemma-2-2B at widths 16k and 65k, applied to residual-stream activations at the token position of the first-letter task. Feature splitting is measured by training $k$-sparse probes on the latent activations of each letter's probe direction for $k$ from 1 to 15 and counting a rise in F1 of more than 0.03 between $k$ and $k+1$ as an additional split; the paper uses the threshold 0.03 after inspecting the F1 curves of a split and of a feature that does not split. The mean number of splits per letter is then plotted by L0 for all 16k and 65k width Gemma Scope autoencoders.

## Remarks

The plot pools the 16k and 65k width autoencoders against L0; it does not compare the two widths at a fixed L0, so the result is a trend in sparsity rather than a width trend. The source does not report how the Gemma Scope autoencoders were trained, so the algorithm and initialization are left unreported. The related measurement of [[Feature absorption rate rises with dictionary width and sparsity]] reports both a width and a sparsity trend for absorption in layers 0 to 17.
