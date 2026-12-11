---
type: definition
kind: object
family: trained-model
summary: "Meta's collection of four autoregressive language models, 6.7B to 65.2B parameters, trained on 1.0T to 1.4T tokens of publicly available data alone."
axis: architecture
source: "[[touvron2023llama]]"
locator: "Abstract; Sections 2.1–2.4 and Table 2"
# Release
developer: "Meta AI"
released: "2023-02"
open-weights: yes
license: "non-commercial bespoke license (the model card of the release)"
modalities: text
config:
# Size
parameters:
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "4M tokens (the same for every model)"
precision:
multi-token-prediction:
data: "English CommonCrawl, five 2017–2020 dumps preprocessed with CCNet, 67%; C4, 15%; GitHub (Apache, BSD and MIT projects only), 4.5%; Wikipedia, 20 languages of the June–August 2022 dumps, 4.5%; Gutenberg and Books3, 4.5%; processed arXiv LaTeX, 2.5%; Stack Exchange, the 28 largest sites, 2%; roughly 1.4T tokens after tokenization, each used once except Wikipedia and Books at about two epochs."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**LLaMA** is Meta AI's collection of autoregressive Transformer language models in four sizes — 6.7B, 13.0B, 32.5B and 65.2B parameters, from 32 layers of width 4096 to 80 layers of width 8192 — trained only on publicly available data: five CommonCrawl dumps through CCNet at 67% of the mixture, C4, GitHub, Wikipedia, books, arXiv and Stack Exchange, roughly 1.4T tokens in all. It trains on more tokens than the [[Chinchilla]] scaling law prescribes — the report's example is that Hoffmann et al. 2022 recommends 200B tokens for a 10B model, while the performance of a 7B model continues to improve even after 1T tokens — on the ground that, given a target performance, the preferred model is the fastest at inference. Its architecture takes the improvements that GPT-3, PaLM and GPT-Neo had proposed: pre-normalization with [[RMSNorm]], the [[SwiGLU]] activation at two thirds of $4d$ instead of $4d$, and [[RoPE]] rotary embeddings at every layer in place of absolute positional embeddings. The blocks are causal [[Multi-head attention]] joined by [[Residual connection]]s, and pretraining runs with [[AdamW]] under a [[Cosine decay|cosine]] schedule that ends at a tenth of the peak learning rate, with 2,000 warmup steps, weight decay 0.1 and gradient clipping 1.0. The report finds LLaMA-13B outperforming GPT-3 (175B) on most benchmarks, and LLaMA-65B competitive with Chinchilla-70B and PaLM-540B.

```quote
We introduce LLaMA, a collection of foundation language models ranging from 7B to 65B parameters. We train our models on trillions of tokens, and show that it is possible to train state-of-the-art models using publicly available datasets exclusively, without resorting to proprietary and inaccessible datasets. In particular, LLaMA-13B outperforms GPT-3 (175B) on most benchmarks, and LLaMA-65B is competitive with the best models, Chinchilla-70B and PaLM-540B.
```

## Remarks

- LLaMA is four models under one name, and the size properties are left empty because their values differ across the four sizes; Table 2 gives them side by side: `params` 6.7B, 13.0B, 32.5B and 65.2B; `dimension` 4096, 5120, 6656 and 8192; `n heads` 32, 40, 52 and 64; `n layers` 32, 40, 60 and 80; `n tokens` 1.0T, 1.0T, 1.4T and 1.4T. The `training-tokens` property is left empty for the same reason.
- The two tables give the same dimensions, heads, layers, batch size, learning rates and tokens, each in its own notation: the card rounds the sizes to 7B, 13B, 33B and 65B and writes the learning rates 3.0E-04 and 1.5.E-04, the report 6.7B, 13.0B, 32.5B and 65.2B and `3.0e^{-4}`, `1.5e^{-4}`. Neither gives a value for a property that this entry leaves empty.
- `config` stays empty: LLaMA was never released on Hugging Face. The weights were distributed through a request form, the code is at https://github.com/facebookresearch/llama, and there is no published configuration file for the linter to read.
- The model card of the release gives the licence as a "Non-commercial bespoke license" and dates the model: trained between December 2022 and February 2023. The paper announces the release to the research community without a date (Abstract); `released` is "2023-02", the date the paper was posted on arXiv (2023-02-27), and `open-weights` follows the release to the research community under that licence.
- The feed-forward width is $\frac{2}{3}4d$ (Section 2.2), two thirds of the width that PaLM uses; `ffn-width` is left empty because the report gives the rule and not a number, and the number would differ across the four sizes.
- The report does not state the context length, the vocabulary size (only that the tokenizer is byte-pair encoding with the SentencePiece implementation, numbers split into digits and unknown UTF-8 characters falling back to bytes), the head dimension, the key-value heads, whether the input and output embeddings are tied, the precision of training, or whether the model predicts more than the next token; those properties are left empty. It does not say which normalization the queries and keys of the attention receive, so `qk-norm` is left empty as well.
- `license` names the licence as the model card words it. The paper itself names no licence: it says only that the data is publicly available and "compatible with open sourcing" (Section 1), and it points at the GitHub repository for the release.
- Section 2.3 says the learning rate and the batch size vary with the size of the model, while Table 2 and Figure 1 give 4M tokens for every size; the four sizes otherwise share one hyper-parameter set: AdamW with $\beta_1 = 0.9$ and $\beta_2 = 0.95$, a cosine schedule ending at 10% of the peak learning rate, weight decay 0.1, gradient clipping 1.0, 2,000 warmup steps. The learning rates are 3.0e-4 for the two smaller models and 1.5e-4 for the two larger ones.
- The report also trains LLaMA-I, the 65B model briefly finetuned on instructions following the protocol of Chung et al. 2022, which reaches 68.9% on five-shot MMLU (Section 4). LLaMA-I is an experiment of the report, not a released model, so this entry describes LLaMA itself and leaves `post-training` empty.
- The report measures the 65B model on RealToxicityPrompts and CrowS-Pairs and finds its toxicity comparable to the literature and its bias slightly lower than GPT-3 and OPT on average, with the largest bias in the religion category (Section 5).