---
type: result
summary: On WikiText-103, a transformer trained on 512 or 1024 tokens with rotary embeddings improves perplexity for 100 to 200 more tokens, the T5 bias for 600 to 800, and sinusoidal embeddings only 20 to 50.
rigor: empirical
provenance: published
source: "[[press2022train]]"
locator: "Section 2.2, Figure 1 and Appendix Tables 2 and 3"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[WikiText-103]]", "[[Autoregressive next-token objective]]"]
uses: ["[[Rotary position embedding]]", "[[T5 relative position bias]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [algorithm, initialization]
review: draft
---

Train transformer language models on [[WikiText-103]] with [[autoregressive next-token objective|next-token prediction]] and evaluate their perplexity on longer validation sequences. Replacing [[sinusoidal positional encoding|sinusoidal position embeddings]] by the [[Rotary position embedding|rotary position embedding]] lets a model trained on 512 tokens improve its perplexity for up to 200 more tokens than it saw in training, and a model trained on 1024 tokens for up to 100 more; the sinusoidal models improve for only 20 and 50 more tokens respectively (Section 2.2, Figure 1 and Appendix Tables 2 and 3 of [[press2022train]]). Replacing them by the [[T5 relative position bias]] extends the range further, to 600 extra tokens for a model trained on 512 tokens and 800 for one trained on 1024 tokens, at the cost of training at least twice as slow (Section 2.2 of [[press2022train]]).

```quote
The perplexity results (Figure 1 and Appendix Tables 2 and 3) are better than the sinusoidal approach: the model with $L=512$ ($L=1024$) improves perplexity with up to $k=200$ ($k=100$) more tokens than it saw during training, but this comes at the cost of slower training and inference (Figure 2). [...] As Figure 1 shows, the T5 bias improves perplexity with longer sequences than the ones it was trained on, i.e., $k=600$ ($k=800$) extra tokens for a model trained on $L=512$ ($L=1024$) input tokens.
```

## Method

The models are those of the Baevski and Auli baseline of [[press2022train]]: 16 transformer layers of dimension 1024, 8 heads, a feedforward inner dimension of 4096, and the word embedding tied to the softmax matrix, trained on WikiText-103 for 205 epochs with no hyperparameter other than the position method and the training length changed (Section 2.1). The rotary and T5-bias models insert their position signal into every attention layer and add none to the values, whereas the sinusoidal model adds embeddings at the input (Section 2.2). Perplexity is measured on the validation set with nonoverlapping inference at lengths from the training length up to 15,000 tokens beyond it.

## Remarks

- The comparison is of how far beyond the training length each encoding improves validation perplexity on one model family, corpus and recipe; the paper does not measure accuracy on downstream tasks.
- [[Sinusoidal positional encodings do not extrapolate to longer sequences]] states the sinusoidal part separately, and [[A linear distance bias lets a language model extrapolate to longer sequences]] states the ALiBi result that the same paper introduces.
- The T5 relative bias reaches the longest extrapolation of the three but trains at least twice as slow as the sinusoidal model, so the source concludes that its extrapolation gives no speed advantage over training the sinusoidal model at the longer length (Section 2.2).
- The paper does not report the optimizer or the initialization, so both are listed as unreported.
