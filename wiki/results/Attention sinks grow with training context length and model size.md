---
type: result
summary: Models form stronger attention sinks at longer training contexts; across the LLaMa 3.1 family the share of heads with a strong sink (first-token attention above 0.8, against 0.3 in the context experiment) rises with size, to 78.29% at 405B.
rigor: empirical
provenance: published
source: "[[barbero2025why]]"
locator: "Sections 4.1 and 4.2, Figures 5 and 6, Tables 1 and 2"
unreported: [target, initialization]
architectures: ["[[Transformers]]"]
shows: ["[[Attention sinks]]"]
review: draft
---

In decoder-only transformers the strength of the attention sink grows with the training context length and, as the source reads it, with the size of the model. Pre-training LLaMa2-style models of roughly 120 million parameters for a fixed 5 billion tokens at different context lengths, the models trained at very short contexts (128) form essentially no sink and those trained at longer contexts form much stronger ones, with the rate at which the sink develops during training increasing with the context length until it saturates, at comparable validation losses. Across the LLaMa 3.1 family — 8B, 70B and 405B parameters, from 1,024 to 16,128 attention heads — the sink metric (the share of heads whose average first-token attention is above 0.8, against 0.3 in the context-length experiment) is 45.97%, 73.49% and 78.29% for the 8B, 70B and 405B models, which the source reads as the sinks becoming stronger as the models get larger while noting that the 8B model has the most active heads of the three; the middle layers are the most active. The sink also follows the packing: with $\langle\text{bos}\rangle$ fixed at the first position in pre-training, removing it at inference removes the sink (0.05% sink rate) and raises the validation loss from 2.69 to 7.56, while without $\langle\text{bos}\rangle$ in pre-training the sink forms at the first token anyway, slightly weaker.

```quote
In Figure 5 (a) we see that, after pre-training, the attention sinks indeed seem to be much more prevalent for models trained on longer contexts, and nearly non-existent for very short-context-trained models. [...] As the models get larger it seems like the sinks become stronger, in accordance with our intuitions from Section 3.
```

## Method

The context-length experiment pre-trains LLaMa2-style models of roughly 120 million parameters, following the setup of [[gu2025when]] (the Attention-Sink codebase), with every model processing the same total of 5 billion tokens at a context length varied across runs; the sink metric is the proportion of heads whose average attention on the first token is above 0.3. The LLaMa 3.1 measurements use the 170 prompts of the [[gu2025when]] validation set, measuring the average attention on the first token over its first 64 tokens with the threshold 0.8 (Appendix C.3, Table 1). The packing experiment trains LLaMA2-style models of 120 million parameters on 30 billion tokens at context length 2048 under causal, intra-doc and fixed-$\langle\text{bos}\rangle$ masking, and measures the sink metric and the validation loss at inference with and without the token (Table 2).

## Remarks

The sink metric is the one of [[gu2025when]], which [[barbero2025why]] adopt; the paper does not define a threshold of its own. The size comparison is within one family with one training pipeline, which the source gives as its reason for the choice, and the pre-training runs are one model size. The bound of Theorem 3.2 is a statement about two tokens of one sequence; the paper reads from it that larger models and longer contexts should have stronger sinks, and its account of the length is that longer context naturally leads to stronger mixing. The correlation is a measurement; the bound an upper bound on a sensitivity computed under an assumption on queries and keys.
