---
type: definition
kind: object
family: trained-model
aliases: [Baichuan 2-7B]
summary: Baichuan's open-weight 7-billion-parameter multilingual language model of September 2023, pretrained on 2.6 trillion tokens with rotary embeddings, the one model of the series that uses RoPE rather than ALiBi.
axis: architecture
source: "[[yang2023baichuan]]"
locator: "Section 2, Section 2.3, Section 2.4, Section 2.5, Table 3, Section 3"
# Release
developer: Baichuan Inc.
released: "2023-09"
open-weights: true
license: "Community License for Baichuan2 Model, on top of Apache 2.0"
modalities: text
config: https://huggingface.co/baichuan-inc/Baichuan2-7B-Base/raw/main/config.json
# Size
parameters: 7.0e9
layers: 32
width: 4096
ffn-width: 11008
head-dimension: 128
attention-heads: 32
key-value-heads: 32
vocabulary: 125696
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SwiGLU]]"
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2.6e12
optimizer: "[[AdamW]]"
schedule: "[[Linear warmup]]"
precision: bf16
data: "General internet webpages, books, research papers, codebases and more; the individual datasets are not listed"
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
review: draft
---

**Baichuan 2 7B** (Baichuan2-7B) is one of the two models of Baichuan 2, a multilingual language model with 7 billion parameters, developed by Baichuan Inc., which builds on its first series — the report describes the series as "large-scale multilingual" — released with open weights in September 2023 and pretrained from scratch on 2.6 trillion tokens together with the 13-billion model of the series. In its Limitations the report says the models are "optimized for Chinese and English for safety" while noting "limitations in other languages" (Section 7). What is particular about it, as the report states, is its position encoding: the 7B model uses [[RoPE]], rotary position embeddings, where the 13B uses [[ALiBi]], which the report describes as "a more recent positional encoding technique that has shown improved extrapolation performance", "to enable further research on bias-based and multiplication-based attention", consistent with Baichuan 1. Its architecture is that of the series (Table 3 and Section 2 of [[yang2023baichuan]], with the numbers of the released weights from the configuration file): 32 Transformer blocks of width 4096, each holding [[Multi-head attention]] with 32 heads of dimension 128, [[SwiGLU]] feed-forward blocks of width 11008 — the rule of $\frac{8}{3}$ of the width, rounded to a multiple of 128, which the report states without saying which way it rounds — and [[RMSNorm]] applied to the input of each block, over a context of 4096 tokens and a 125696-token byte-pair-encoding vocabulary. It was pretrained with the [[AdamW]] optimizer at a maximum learning rate of $2\times 10^{-4}$, a 2000-step linear warmup followed by cosine decay to the minimum learning rate, in BFloat16 mixed precision; its chat variant Baichuan2-7B-Chat was post-trained by supervised fine-tuning on over 100k samples and [[Reinforcement learning from human feedback]] with [[Proximal policy optimization|PPO]].

```quote
In this technical report, we introduce Baichuan 2, a series of large-scale multilingual language models. Baichuan 2 has two separate models, Baichuan 2-7B with 7 billion parameters and Baichuan 2-13B with 13 billion parameters. [...] Both models were trained on 2.6 trillion tokens, which to our knowledge is the largest to date [...] [...] Building on Baichuan 1, we adopt Rotary Positional Embedding (RoPE) Su et al. (2021) for Baichuan 2-7B and ALiBi Press et al. (2021) for Baichuan 2-13B. [...] To enable further research on bias-based and multiplication-based attention, we apply RoPE on Baichuan 2-7B and ALiBi on Baichuan 2-13B, consistent with Baichuan 1.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released base weights, whose address is in `config`: `num_hidden_layers` 32, `hidden_size` 4096, `intermediate_size` 11008, `num_attention_heads` 32, `vocab_size` 125696, `model_max_length` 4096, `hidden_act` silu, `tie_word_embeddings` false. They agree with Table 3 of the report, which lists for Baichuan 2-7B the hidden size 4,096, the FFN size 11,008, 32 heads, 32 layers, a sequence length of 4,096, a maximum learning rate of $2\times 10^{-4}$ and RoPE as the positional embedding. The configuration has no key for the dimension of one attention head; it is the width 4096 divided by the 32 heads, 128. It has no key for the number of key-value heads either, so the entry fills it in from the report's "num heads" of 32, with one set of queries, keys and values per head; the report states no grouped-query attention.
- `parameters` is left to the report's "7 billion parameters" (Abstract); no source gives the exact count.
- The entry names the base model `Baichuan2-7B-Base`; the report also describes a chat model, `Baichuan2-7B-Chat`, which the entry covers in its post-training sentence. The plan line of the hub names `baichuan-inc/Baichuan2-7B-Chat` on Hugging Face, but `config` points at the repository of the base weights, as the entry of the 13B model of the series does.
- `head-dimension` is 128 by division, as above; no source states it as a number.
- The report states the SwiGLU feed-forward width by the rule "$\frac{8}{3}$ hidden size and rounded to the multiply of 128" (Section 2.4) and gives 11,008 in Table 3 and in the configuration's `intermediate_size`; it does not say which way the rule rounds. The arithmetic decides it: $\frac{8}{3}$ of 4096 is 10922.7, whose nearest multiple of 128 is 10880, so 11008 ($128 \times 86$) is the rule's result rounded *up*. The entry reads the rule as rounding up to reach the number the source states.
- The report states that Layer Normalization is applied "to the input of the Transformer block" and that the implementation is the RMSNorm of Zhang and Sennrich (2019), which computes only the variance of the input features; the entry reads this as the normalization of every block standing before it, `norm-placement: pre`, and names it in `normalization`. The reading is the entry's: the report never uses the word "pre", and the released implementation the entry could ground it in was not opened for this note.
- `qk-norm` is left empty: neither the report nor the model card says whether the queries and keys are normalized before their product.
- The tokenizer is byte-pair encoding from SentencePiece with a vocabulary of 125,696, up from 64,000 in Baichuan 1, with a maximum token length of 32 and digits split individually (Section 2.3). The report also describes two training stabilizers of the series, NormHead, the normalization of the output embeddings, and a max-z loss on the largest logit; the entry does not fill a property with either, as the catalogue has no property for them.
- `schedule` links [[Linear warmup]] for the first phase, "2,000 linear scaling steps reaching to the max learning rate"; the report also states the cosine decay that follows it to the minimum learning rate, which matches no single entry of the catalogue, whose `schedule` property takes one entry.
- `batch-size` is left empty: the report states no batch size for the pretraining.
- `multi-token-prediction` is left as not stated: the report does not say that the model is trained to predict more than the next token.
- `data` is what Section 2.1 discloses: "general internet webpages, books, research papers, codebases, and more", with clustering and deduplication before sampling; the composition is shown only in Figure 1 of the report, which names no individual dataset.
- `training-tokens` follows the report's "2.6 trillion tokens" (Abstract, Section 1); Section 5.6 names the final released checkpoint of Baichuan 2-7B-Base as the "2,640 billion tokens checkpoint", the intermediate checkpoints ranging from 220 billion tokens to it.
- `post-training` names [[Reinforcement learning from human feedback]]: the alignment of the chat models is supervised fine-tuning on over 100k annotated samples followed by RLHF in which a reward model trained on responses generated by the Baichuan 2 model family itself drives [[Proximal policy optimization|PPO]] (Section 3.2). The catalogue has no entry for supervised fine-tuning. The report also states that DPO was employed at the onset of safety reinforcement (Section 4.2), which the `post-training` property does not name as it covers the whole alignment. `reasoning-mode` is left empty: the report says nothing about a reasoning mode.
- `released: "2023-09"` is the month the report first appeared on arXiv: submitted 19 September 2023 (v1), with later revisions up to v4 on 17 April 2025; the report gives no release date of its own, and the model card on Hugging Face lists no date.
- `license`: the model card states that community use requires adherence to Apache 2.0 and the Community License for Baichuan2 Model, a custom license that grants commercial use to applicants meeting its conditions (daily active users below one million, not a software or cloud service provider, no re-licensing); commercial use otherwise needs an application by email.
- The report writes the architecture's symbols only in its Table 3, without named symbols; the entry names the sizes in words rather than translating them.