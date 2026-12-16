---
type: result
summary: In small LLaMA-style autoregressive language models trained from random initialization, the attention sink on the first token emerges between roughly 1,000 and 2,000 optimization steps of pre-training.
rigor: empirical
provenance: published
source: "[[gu2025when]]"
locator: "Section 4, Figure 4; Section 3.3, Table 1"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Models are trained from scratch from random initializations]]", "[[AdamW]]"]
unreported: [architecture, regime]
architectures: ["[[Transformers]]"]
shows: ["[[Attention sinks]]"]
about: ["[[Location of attention sinks]]"]
review: draft
---

In autoregressive transformer language models pre-trained from random initialization by next-token prediction, the attention sink on the first token is not present at initialization and forms during pre-training: in the paper's default setup — LLaMA-style models of roughly 60 million parameters trained on 5 billion tokens of the Pile at context length 2048 — the run the paper plots (Figure 4, Middle) has the sink metric start to rise between about 1,000 and 2,000 optimization steps, and the sink grows more obvious as pre-training progresses. The sink is not a property of natural language alone: it exists across the input domains of the Pile (the source finds input domains have negligible effects on the metric), remains on random token sequences sampled from the tokenizer vocabulary in the four open-sourced models the source measures (GPT2-XL, Mistral-7B, LLaMA2-7B, LLaMA3-8B), and emerges in Pythia-14M; only in the Pythia family do larger models have more obvious sinks. With a smaller learning rate the emergence is delayed and the sink is less obvious even when the number of training steps is compensated.

```quote
under our default setup, attention sink emerges after certain optimization steps, e.g., between 1k and 2k steps. With the progression of pre-training, attention sink becomes more obvious. [...] attention sink emerges in small LMs, even in Pythia-14M. Only in Pythia family, larger-sized LMs tend to have more obvious attention sink.
```

## Method

The pre-training runs are LLaMA-style models of roughly 60 million parameters (hidden dimension 768, 10 blocks, 8 heads, SwiGLU, rotary embeddings, pre-norm), trained on 5 billion tokens sampled from the Pile at context length 2048, batch size 1 million tokens, for 20k steps with a cosine learning-rate schedule of peak 4e-4 and [[AdamW]] with weight decay 0.1. The training objective is the auto-regressive log-likelihood of the chunk, $\mathcal{L} = \sum_{t=2}^{C} \log p_{\theta}(x_{t} \mid x_{<t})$, the next-token cross-entropy that [[Next-token prediction on text]] names; the source gives no other objective in the default setup. The sink metric is the one of [[gu2025when]]: the fraction of the $L \times H$ heads whose average attention on the first token over sequences of length $T_{\text{seq}} = 64$ exceeds the threshold $\varepsilon_{\text{sink}} = 0.3$, measured on 100 sequences of the validation set. The timing of the emergence is read from the sink metric plotted against the optimization steps of the same run as the training loss (Figure 4, Middle). The random-token experiment replaces the input of a trained model by $T_{\text{seq}}$ tokens drawn uniformly from the tokenizer vocabulary (Table 1, Left).

> [!notation]
> - $T_{\text{seq}}$ — the length of the sequences the attention is measured on.
> - $\varepsilon_{\text{sink}}$ — the threshold of the sink metric: a head counts as a sink head when its average attention on the first token exceeds it.
> - $C$ — the context length of the chunks: the number of tokens of one chunk the loss sums over.

## Remarks

- The paper reports the timing of the emergence in one default setup — one model size, one data order, one learning rate — and in the Pythia family across sizes; it does not sweep the step at which the sink forms across setups.
- The measurement is of the trained models' attention; the paper does not record what the attention weights of a head do between initialization and the emergence, and the sink metric is an average over heads, not a trajectory of one head.
- The sink disappears when the training data are cut below the default with the batch size and optimization steps fixed (Figure 5, Right), and weight decay larger than the default of 0.1 encourages the sink up to 0.5–1.0 while much larger weight decay removes it (Table 2); the emergence therefore depends on the optimization and on the amount of data, not on the architecture alone.
- The paper also reports that with repeated tokens the attention sink disappears for the Mistral and LLaMA models (Table 1, Left), and proves for LMs with NoPE, relative PE, ALiBi and Rotary that if the first $T_{\text{seq}}$ tokens are the same their hidden states are the same, so they all have massive activations and disperse the sink (Appendix C.1, Propositions 1–4).
- The models are small: the pre-training experiments use roughly 60 million parameters and the scale-up reaches 1 billion; the paper does not measure when the sink forms at larger scale.
