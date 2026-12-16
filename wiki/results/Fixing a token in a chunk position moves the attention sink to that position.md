---
type: result
summary: When a fixed token is placed at the second or third position of every packed chunk during pre-training, the paper reports the attention sink appears on that fixed token instead of on the first token.
rigor: empirical
provenance: published
source: "[[gu2025when]]"
locator: "Section 5, Table 10 (Right)"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Models are trained from scratch from random initializations]]", "[[AdamW]]"]
unreported: [regime]
architectures: ["[[Transformers]]"]
shows: ["[[Attention sinks]]"]
about: ["[[Location of attention sinks]]"]
review: draft
---

In autoregressive transformer language models pre-trained from random initialization on documents packed into chunks, when one fixed token $x_{\text{fix}}$ is placed at a chunk position other than the first and the models are pre-trained on that modified corpus, the paper reports that the attention sink appears on the fixed token and not on the first token of the chunk in all its runs: with the token fixed at the first position the first-position sink metric is 74.11%, and with the token fixed at the second or the third position the metric of the sink moves to that position — 69.03% at the second and 69.64% at the third — while the first-position metric is 0.00% in both. The sink-token pre-training of [[xiao2024efficient]] placed a learnable token at the first position of every training sample, which [[gu2025when]] reads as fixing the token at the first position; [[gu2025when]] also fixes the token at the second and third positions, and the sink is the fixed token in those runs.

```quote
Fixing token in a specific position. Xiao et al. (2023b) considered a learnable token in the first token position within each chunk, which can be considered as $\bm{x}_{1}\sim\mathbb{I}(\bm{x}=\bm{x}_{\textrm{fix}})$. We also consider fixing the token $\bm{x}_{\textrm{fix}}$ in the second/third token position during pre-training. Consequently, the attention sink always appears in the fixed token instead of the first token, as shown in Table 10(Right).
```

## Method

The metric is the threshold-based one of [[gu2025when]]: a head has a sink on token $k$ when its average attention on that token, $\alpha_{k}$, exceeds a threshold $\varepsilon_{\text{sink}}$, and the metric of the model is the fraction of its $L \times H$ heads with a sink, measured on 100 validation sequences of length $T_{\text{seq}} = 64$ without a beginning-of-sequence token. In each experiment, the corpus is packed into chunks and one token is fixed at a chunk position during pre-training — the same token in every chunk — and the model is pre-trained from random initialization by next-token prediction in the paper's default setup — the next-token cross-entropy that [[Next-token prediction on text]] names, with [[AdamW]] as the optimizer, a cosine learning-rate schedule and weight decay 0.1; the metric is then measured at each position $k$. The percentages are the metric measured on the trained models' attention (Table 10, Right).

> [!notation]
> - $\alpha_{k}$ — the average attention that the model's queries give to token $k$.
> - $\varepsilon_{\text{sink}}$ — the threshold of the sink metric: a head counts as a sink head when its average attention on a token exceeds it.
> - $T_{\text{seq}}$ — the length of the sequences the attention is measured on.
> - $x_{\text{fix}}$ — the token fixed at a chunk position during pre-training.

## Remarks

- One token is fixed at one position per run, in the paper's default setup; the source does not report runs with the token fixed at later positions, nor a run with the fixed token's own identity varied.
- The paper states that the sink appears in the fixed token in its runs at the second and third positions; the page reads the two experiments — this one and [[Resampling the first tokens of chunks moves the attention sink along with them]] — together as saying that the position the corpus puts a fixed token at, rather than the identity or the frequency of the token, is where the sink forms; neither paper states this.
- The result is measured on small models (roughly 60 million parameters) pre-trained from random initialization; [[Attention sinks grow with training context length and model size]] measures the strength of the sink at larger contexts and sizes, and does not say whether the fixed-position rule holds at those scales.
- The learnable token at the first position is the sink token of [[xiao2024efficient]]: a model pre-trained with it streams stably with only that token kept, and [[Initial tokens collect a large share of attention regardless of content]] records that without it the sink forms at the first token anyway.