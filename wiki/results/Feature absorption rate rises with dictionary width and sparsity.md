---
type: result
summary: Across the Gemma Scope dictionaries of layers 0 to 17, the mean feature absorption rate is higher for wider dictionaries and for dictionaries with a smaller number of active latents.
rigor: empirical
provenance: published
source: "[[chanin2024absorption]]"
locator: "Section 5.3, Figure 9"
shows: ["[[Feature absorption]]"]
quantity: ["[[Feature absorption rate]]"]
assumes: ["[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Gemma-2-2B residual stream (definition)]]"]
unreported: [algorithm, initialization]
architectures: ["[[Transformers]]"]
review: draft
---

For every Gemma Scope residual-stream dictionary of width 16k and 65k at layers 0 to 17 of Gemma-2-2B, the paper computes the [[Feature absorption rate]] on the first-letter task. The mean rate is higher for the wider dictionaries and for the dictionaries with a smaller number of active latents, that is, with a sparser dictionary.

```quote
We see absorption rate increases with higher sparsity and higher SAE width. Lower L0 likely pushes the SAE to absorb dense features like spelling information, increasing feature sparsity. Feature absorption rate vs L0 for Gemma Scope SAEs layers 0-17 is shown in Figure 9(b).
```

## Method

The feature splits of a letter are found with a $k$-sparse probe, and the false negatives of the resulting latents are the tokens that the probe classifies correctly but none of the latents fires on. Up to 200 of them are sampled per letter when there are more, and each is ablated latent by latent with integrated gradients on the first-letter metric. A token counts as absorbed when one latent has the most negative ablation effect, leads the next by at least 1.0, and has a cosine similarity with the probe above 0.025. The rate is the number of absorbed tokens divided by the number of true positives of the probe, averaged over letters. The paper reports the mean rate against the layer and against the number of active latents for the 16k and 65k dictionaries.

## Remarks

The paper's phrase is "higher sparsity", and its next sentence makes clear that this means a smaller L0: the number of latent activations that fire on average. The rate is not measured past layer 17, because the ablation on the subject token stops affecting the model's answer once attention has moved the first-letter information to the prediction token around layer 18.

The paper reports that absorption also occurs in the L1 dictionaries it trains itself on Qwen2 0.5B and Llama 3.2 1B and in TopK dictionaries on Llama 3.2 1B (Figure 9(c)). Those models are not the data condition of this statement, which is Gemma-2-2B, and the paper does not report their rate as a function of width or sparsity in the same table.

The paper does not report how the Gemma Scope autoencoders were trained, so the algorithm and the initialization of the autoencoder are left unreported here.
