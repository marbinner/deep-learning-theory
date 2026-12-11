---
type: definition
kind: object
family: trained-model
summary: "The Allen Institute for AI's 32-billion-parameter dense decoder-only language model, the base checkpoint of the Olmo 3 family, released with open weights."
axis: architecture
source: "[[olmo2025olmo]]"
locator: "Section 3.2, Table 33; Tables 4 and 35"
# Release
developer: Allen Institute for AI (Ai2)
released: "2025-11"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/allenai/Olmo-3-1125-32B/raw/main/config.json
# Size
parameters: 32233522176
layers: 64
width: 5120
ffn-width: 27648
attention-heads: 40
key-value-heads: 8
vocabulary: 100278
context-length: 65536
tied-embeddings: false
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "3 sliding-window : 1 full, the last layer full"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: post
# Pretraining
training-tokens: 5.5e12
schedule: "[[Cosine decay]]"
batch-size: 8,388,608 tokens
precision: bf16
data: "Dolma 3 Mix, a 5.93T-token mix of Common Crawl web text (76.1%), olmOCR science PDFs (13.6%), Stack-Edu code (6.89%), arXiv papers, FineMath 3+ and Wikipedia and Wikibooks, then 100B tokens of Dolma 3 Dolmino Mix twice and 100B tokens of Longmino Mix"
review: draft
---

**Olmo 3 32B** is the 32-billion-parameter base checkpoint of the Olmo 3 family of fully open language models, a dense decoder-only Transformer released with open weights by the Allen Institute for AI. Its 64 blocks have a width of 5120 and a feed-forward width of 27648, with 40 query heads and 8 key and value heads in [[Grouped-query attention]], and its attention alternates [[Sliding-window attention]] over 4096 tokens in three of every four layers with full attention, the last layer always full. Each block uses [[RMSNorm]], normalizes its queries and keys, and applies the [[SwiGLU]] activation in its feed-forward block, and positions are encoded by [[RoPE]] with a base of 500,000, scaled by [[YaRN]] on the full-attention layers. It was pretrained on 5.5 trillion tokens of Dolma 3 Mix, then midtrained on 100 billion tokens of Dolma 3 Dolmino Mix, twice with different data orders and averaged, and given long-context extension on 100 billion tokens of Longmino Mix, which raises its context to 65536 tokens; the Olmo 3 Think and Instruct variants are post-trained from this base model.

```quote
Olmo 3 modeling and training largely follows that of OLMo 2. We focus this section on the key differences and refer to the appendix for further details. [...] We adopt a decoder-only transformer architecture based on Vaswani et al. (2017). Details of the architecture are presented in Table 33 in Appendix A.2. Compared to OLMo 2: [...] We train with a context window of 8192 tokens (increased from 4096 tokens for OLMo 2) during pretraining and midtraining stages. [...] To support scalable pretraining at longer sequence lengths, and to keep inference costs manageable, we introduce a sliding window attention (SWA) pattern (Beltagy et al., 2020) in which each token can attend to previous tokens in a window of size 4096. We add SWA at three out of every four layers, and ensure that the last layer always uses full attention.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, at the address in `config`. It agrees with Table 33 of the report on the 64 layers, the width of 5120, the 40 query heads and 8 key and value heads, the SwiGLU activation, the RMSNorm, the QK-Norm, the sliding-window pattern over three of every four layers, the rotary base of 500,000 and the application of YaRN to the full-attention layers, and it gives the feed-forward width of 27648, the vocabulary of 100,278 tokens, the context length of 65,536, the untied input and output embeddings and the factor of the YaRN scaling, which Table 33 does not give.
- The report and the model card call the model 32B parameters; the safetensors metadata of the released weights counts 32,233,522,176. The entry uses that count, and leaves `active-parameters` empty because the model is dense and every parameter acts on a token.
- The configuration gives no head dimension; the width of 5120 over 40 query heads gives 128, which the entry leaves out of `head-dimension` rather than record a number that no source states.
- The report does not state the optimizer of pretraining or whether the model is trained to predict more than the next token, so `optimizer` and `multi-token-prediction` are left empty. Table 33 lists the layer norm as applied to outputs, after the attention and feed-forward sub-blocks, which is `post`.
- The report describes no block connection in words and Table 33 lists none, so `connection` is left empty.
- The learning-rate schedule is a cosine decay over 5.93T tokens, truncated at 5.5T tokens, after a 2000-step warmup; the entry links [[Cosine decay]] for the decay and gives the truncation here.
- The 32B pretraining run uses a batch of 8,388,608 tokens and bfloat16 precision (Table 35, Section 3.2), and its midtraining is run twice on 100B tokens and the checkpoints averaged (Table 35, model card).
- This entry is the base checkpoint, which has no post-training; the report builds Olmo 3 Think and Olmo 3 Instruct from it by supervised finetuning, preference tuning and reinforcement learning. `post-training`, `reasoning-mode` and `distilled-from` are therefore left empty.
- The model card of the released weights gives the Apache 2.0 licence, English as the language, and 5.50 trillion training tokens, and the Hugging Face record dates the repository to November 2025; neither states a day of release.
