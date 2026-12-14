---
type: definition
kind: object
family: trained-model
summary: "Alibaba Cloud's open-weight 7B language model of August 2023, the first of the Qwen series: a LLaMA-style Transformer with RoPE, RMSNorm and SwiGLU, pretrained on 2.4T tokens of a corpus of up to three trillion tokens."
axis: architecture
source: "[[bai2023qwen]]"
locator: "Section 2.3, Section 2.4, Table 1; Section 3"
# Release
developer: "Alibaba's Qwen team"
released: "2023-08"
open-weights: true
license: "Tongyi Qianwen License Agreement"
modalities: text
config: https://huggingface.co/Qwen/Qwen-7B/raw/main/config.json
# Size
parameters: 7721324544
active-parameters:
layers: 32
width: 4096
ffn-width: 22016
head-dimension: 128
attention-heads: 32
key-value-heads:
vocabulary: 151936
context-length: 32768
tied-embeddings: false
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
training-tokens: 2.4e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: 4M tokens
precision: bf16
multi-token-prediction:
data: "A multilingual corpus of up to three trillion tokens of public web documents, encyclopedias, books and code, with quality filtering, deduplication and high-quality instruction data; the 7B model was pretrained on 2.4 trillion tokens of it"
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Qwen-7B** is the 7-billion-parameter base language model of Qwen, the first series of Alibaba Cloud's Qwen team, released with open weights in August 2023 under the Tongyi Qianwen License Agreement and pretrained on 2.4 trillion tokens of a multilingual corpus of up to three trillion tokens. Its architecture is a modified LLaMA (Section 2.3 of [[bai2023qwen]]): 32 blocks of width 4096, each holding [[Multi-head attention]] with 32 heads of dimension 128 — the report keeps the input and output embeddings untied and the biases of the QKV layer of attention, applies [[RMSNorm]] with pre-normalization in place of layer normalization, and takes [[SwiGLU]] as the activation of a feed-forward block of width 22016, $\frac{8}{3}$ of the hidden size; positions are encoded by [[RoPE]], with the inverse frequency matrix computed in FP32. The configuration of the released weights records the same architecture for this checkpoint — 32 layers, width 4096, head dimension 128, feed-forward width 22016 — and gives the vocabulary as 151936 tokens and the longest position as 32768, where the report trains with a context of 2048 and extends it at inference only, by NTK-aware interpolation of [[RoPE]], LogN-Scaling and window attention (Section 2.5); the released weights hold 7,721,324,544 parameters in all. Pre-training is next-token prediction in BFloat16 mixed precision with the [[AdamW]] optimizer under a cosine learning-rate schedule decayed to 10% of the peak, over batches of 4M tokens (Section 2.4); the report also releases the aligned chat model Qwen-7B-Chat, post-trained by supervised fine-tuning and then [[Reinforcement learning from human feedback]] in which a reward model drives [[Proximal policy optimization|PPO]] (Section 3).

```quote
Qwen is designed using a modified version of the Transformer architecture. Specifically, we have adopted the recent open-source approach of training large language models, LLaMA (Touvron et al., 2023a) [...] We have chosen RoPE (Rotary Positional Embedding) (Su et al., 2021) as our preferred option for incorporating positional information into our model. [...] For most layers, we remove biases following Chowdhery et al. (2022), but we add biases in the QKV layer of attention [...] Additionally, we have replaced the traditional layer normalization technique described in (Ba et al., 2016) with RMSNorm (Jiang et al., 2023). [...] We have selected SwiGLU (Shazeer, 2020) as our activation function [...] We have opted for the untied embedding approach instead of tying the weights of input embedding and output projection. [...] We train models with context lengths of $2048$. [...] We adopt the standard optimizer AdamW (Kingma & Ba, 2014; Loshchilov & Hutter, 2017) for pretraining optimization. [...] We use a cosine learning rate schedule [...] The learning rate is decayed to a minimum learning rate of $10\%$ of the peak learning rate. All the models are trained with BFloat16 mixed precision for training stability. [...] This process involves training a reward model and using Proximal Policy Optimization (PPO) (Schulman et al., 2017) to conduct policy training.
```

## Remarks

- The report describes the architecture of the Qwen series once, as a family (Section 2.3), and Table 1 gives the numbers of the 7B model: hidden size 4096, 32 heads and 32 layers. The configuration of the released weights records the same architecture for this checkpoint, and gives what Table 1 does not: the feed-forward width of 22016 (`intermediate_size`), the head dimension of 128 (`kv_channels`), the vocabulary of 151936 tokens (`vocab_size`) and the untied embeddings (`tie_word_embeddings` false), which the report states in words. The configuration sets `no_bias` to true, the flag that removes biases from most layers, with the biases of the QKV layer kept as Section 2.3 states.
- `key-value-heads` is left empty: the configuration gives no separate number of key and value heads, and no source states one. The code of the released checkpoint (`modeling_qwen.py`) computes one key and one value per head, so the architecture is [[Multi-head attention]]; the report says nothing about grouping.
- `context-length` is the configuration's `max_position_embeddings` of 32768, the longest position the released weights are made for. The report trains with a context of 2048 tokens (Section 2.4) and extends the context at inference only, by NTK-aware and dynamic NTK-aware interpolation, LogN-Scaling and window attention (Section 2.5); the configuration carries those extensions as the flags `use_dynamic_ntk` and `use_logn_attn`, and its `seq_length` of 8192 is one of the lengths the report's Table 3 evaluates: with dynamic NTK alone the perplexity at 8192 is 3.66, and the table's last column, 16384, is the length the full combination of techniques keeps at low perplexity (5.71 for dynamic NTK alone, 4.32 with LogN-Scaling and window attention added). `positional-encoding` names only [[RoPE]]: the rotary embeddings of the model, with the base of 10000 the configuration records.
- `parameters` is the exact total of the released safetensors in bfloat16, 7,721,324,544, which the record of the model card on Hugging Face gives; the report gives the size only as the rounded 7B of Table 1. `active-parameters` is left empty: no source gives a figure for it, and the model is dense, so every parameter acts on a token. The report does not name the feed-forward width as a number: Section 2.3 gives it as $\frac{8}{3}$ of the hidden size, which the configuration records as 22016 (`intermediate_size`).
- `vocabulary` is the configuration's `vocab_size` of 151936, the number of rows of the embedding table of the released weights. Section 2.2 of the report gives the vocabulary of the series as approximately 152K tokens, built from the cl100k_base tokenizer with added Chinese characters and words; the model card of the released weights says the model "uses a vocabulary of over 150K tokens", and its model-details table lists a vocabulary of 151851, a figure that differs from the configuration's 151936.
- The report gives the corpus of the series as up to three trillion tokens of public web documents, encyclopedias, books and code, multilingual with English and Chinese (Section 2.1); Table 1 gives the 7B model 2.4T training tokens, which `training-tokens` records, and the model card of the released weights says the same, "over 2.4 trillion tokens". `batch-size` is the 4M of Table 1, and `precision` the BFloat16 mixed precision of Section 2.4. `multi-token-prediction` is left empty: the report says nothing of a multi-token prediction.
- `post-training` names [[Reinforcement learning from human feedback]]: the alignment of the chat models is supervised fine-tuning on chat-style data (Section 3.1), then RLHF in which a reward model built from the same-sized Qwen drives [[Proximal policy optimization|PPO]] with a KL divergence coefficient of 0.04 (Section 3.2). The catalogue has no entry for supervised fine-tuning, so only the reinforcement-learning algorithm is named; the property describes the released Qwen-7B-Chat, not this base checkpoint. `reasoning-mode` is left empty: the report says nothing about a reasoning mode, and this entry is the base model.
- `released` is the month the repository of the released weights was created on Hugging Face, 2023-08-03. The report itself is dated 2023-09-28, after the release. The licence is the Tongyi Qianwen License Agreement, as the model card of the released weights states (`license_name` tongyi-qianwen-license-agreement, with its link to the licence in the QwenLM/Qwen repository); the model card describes Qwen-7B as the 7B-parameter version of the Qwen series "proposed by Alibaba Cloud", which `developer` names.