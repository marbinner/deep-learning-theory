---
type: result
summary: Resampling the first token of packed chunks in pre-training leaves the attention sink on the first position, while resampling the first two tokens moves it to the second position.
rigor: empirical
provenance: published
source: "[[gu2025when]]"
locator: "Section 5"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Models are trained from scratch from random initializations]]", "[[AdamW]]"]
unreported: [regime]
architectures: ["[[Transformers]]"]
shows: ["[[Attention sinks]]"]
about: ["[[Location of attention sinks]]"]
review: draft
---

In autoregressive transformer language models pre-trained from random initialization on documents packed into chunks, where the training corpus is modified by resampling tokens at the starts of the chunks, the position of the attention sink moves with the tokens that are placed at the starts of the chunks: resampling the first token of every chunk uniformly from the tokenizer vocabulary keeps the sink metric on the first position at 27.03%, even larger than the default setup's, which the source reads as further evidence of the low semantic information of the sink token — while resampling the first two tokens shifts the sink to the second position of the chunk, with the second token carrying the metric 14.08% and the first token only 1.98%. Resampling only the second token leaves the sink always on the first token, with the metric 20.99%, and with more random tokens during pre-training the sink tends to disappear (the paper does not say what "more random tokens" means beyond the resampling rules above).

```quote
Randomness in data distribution. After packing documents into chunks, we re-sample the first token within the chunk $\bm{x}_{1}\sim\textrm{Uniform}(\mathbb{V})$. The trained LM has the metric $\textrm{Sink}_{1}^{\epsilon}=\textrm{27.03\%}$, even larger than the default setup. This further validates the low semantic information of the sink token. [...] We also consider $\bm{x}_{1}\textrm{,}\,\bm{x}_{2}\sim\textrm{Uniform}(\mathbb{V})$, and we find attention sink shifts to the second token with $\textrm{Sink}_{2}^{\epsilon}=\textrm{14.08\%}$ while the attention sink on the first token is much less obvious $\textrm{Sink}_{1}^{\epsilon}=\textrm{1.98\%}$. But when only sample $\bm{x}_{2}\sim\textrm{Uniform}(\mathbb{V})$, the attention sink still always appears on the first token ($\textrm{Sink}_{1}^{\epsilon}=\textrm{20.99\%}$).
```

## Method

The metric is the threshold-based one of [[gu2025when]]: a head has a sink on token $k$ when its average attention on that token, $\alpha_{k}$, exceeds a threshold $\varepsilon_{\text{sink}}$, and the metric of the model is the fraction of its $L \times H$ heads with a sink, measured on 100 validation sequences of length $T_{\text{seq}} = 64$. The resampling experiments modify the pre-training data: documents are packed into chunks of the context length and the tokens named are resampled uniformly from the tokenizer vocabulary at the positions named, before the model is pre-trained from random initialization by next-token prediction in the paper's default setup: the next-token cross-entropy that [[Next-token prediction on text]] names, with [[AdamW]] as the optimizer, a cosine learning-rate schedule and weight decay 0.1. The percentages are the metric measured on the trained models' attention.

> [!notation]
> - $\alpha_{k}$ — the average attention that the model's queries give to token $k$.
> - $\varepsilon_{\text{sink}}$ — the threshold of the sink metric: a head counts as a sink head when its average attention on a token exceeds it.
> - $T_{\text{seq}}$ — the length of the sequences the attention is measured on.

## Remarks

- The experiment is one run per resampling rule, on the paper's default setup (LLaMA-style models of roughly 60 million parameters, 5 billion tokens of the Pile, context length 2048), and the source gives no sweep of how many chunk positions are resampled between the rules; it reports only the tendency that with more random tokens the sink tends to disappear.
- The finding is about the position the sink takes under a changed data distribution and not about which position a model trained on the unmodified distribution chooses; [[Initial tokens collect a large share of attention regardless of content]] measures that choice on models trained on natural text.
- The paper resamples the first token within each chunk (its wording leaves the scope of the resample open); the sink is on the first position when the token at it is a uniform draw, and the paper says nothing about frequency, so it does not separate the position from the tokens' frequency.
- [[Fixing a token in a chunk position moves the attention sink to that position]] is the matching experiment in which the token at a position is fixed rather than resampled.