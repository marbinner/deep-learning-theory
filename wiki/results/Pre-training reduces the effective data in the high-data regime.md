---
type: result
summary: In the high-data regime pretraining can reduce the effective data transferred, and the smallest fine-tuned models did not reach from-scratch performance even at ten or a hundred times the data a from-scratch model needs.
rigor: empirical
provenance: published
source: "[[hernandez2021scaling]]"
locator: "Section 3.1 and Figure 6"
assumes: ["[[Pre-training on natural language and fine-tuning on Python code]]", "[[Token-level cross-entropy on Python code]]", "[[Initialization from a pretrained language model]]", "[[High-data regime of fine-tuning]]", "[[Cross-entropy of the next token]]", "[[Adam]]"]
shows: ["[[Ossification]]"]
quantity: ["[[Effective data transferred]]"]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

In the [[High-data regime of fine-tuning|high-data regime]], pretraining can reduce the [[Effective data transferred|effective data transferred]], which is [[Ossification|ossification]]. For the paper's small fine-tuned models the effective data was reduced: they did not reach the performance of a from-scratch model of the same size even when they were trained on ten or a hundred times the amount of Python that a from-scratch model needs.

> [!notation]
> - $D$ — the size of the fine-tuning set, in characters; $D(N)$ is the amount of Python data, in characters, that a from-scratch model of $N$ parameters would need to reach 99% of the performance that infinite Python data would yield for that size.
> - $N$ — the number of non-embedding parameters: the number of model parameters excluding the vocabulary and positional embeddings.

```quote
Throughout this work, we focus on the data-limited regime, because that is when pre-training is of most practical use. When $D/D(N)$ approaches 1.0 we observe that pre-training reduces our effective data, and our small fine-tuned models were unable to reach trained form scratch performance even as they were trained on 10x or 100x $D(N)$.
```

## Method

The models are the smallest of the paper's Transformers, of about 1 million non-embedding parameters, fine-tuned on datasets of more than $10^{8}$ Python characters, which the paper plots for ratios $D/D(N)$ approaching one, that is, of the order of the data at which a model of that size reaches 99% of the performance that infinite Python data would yield (Figures 5 and 6). The paper notes that the curve of Figure 6 rests on the fit of $D(N)$, which was noisy (Appendix A), and that its estimation of the effective data goes through an interpolation that is poorly conditioned in the high-data regime (Appendix D).

## Remarks

- The paper says that it is entirely possible that large models would behave differently in this regime, and that sufficient tuning might recover from what it calls a particularly bad initialization; it did not investigate either question (Section 3.1).
- The paper reads ossification as evidence that the weights can saturate, so that they become unable to absorb new information well, and says that the effect scales predictably (Section 6.6).
- The paper does not state the sign of the effective data transferred in this regime: it reports that pre-training reduces the effective data and that its small fine-tuned models did not reach from-scratch performance. Read against the low-data law, which gives a positive effective data transferred, the effect the paper reports in the high-data regime goes the other way; the paper states no sign.
