---
type: definition
kind: object
family: trained-model
summary: "Hugging Face's 1.7-billion-parameter dense decoder-only language model of October 2024, overtrained on 11T tokens in four stages of web, code and mathematics data and released with open weights under Apache 2.0."
axis: architecture
source: "[[allal2025smollm2]]"
locator: "Section 4.1 and Appendix A Table 6 for the architecture and training; Section 4.6 for the context extension; Sections 5.1-5.3 for the post-training"
# Release
developer: Hugging Face
released: "2024-10-30"
open-weights: yes
license: Apache 2.0
modalities: text
config: https://huggingface.co/HuggingFaceTB/SmolLM2-1.7B/raw/main/config.json
# Size
parameters: 1711376384
active-parameters:
layers: 24
width: 2048
ffn-width: 8192
head-dimension:
attention-heads: 32
key-value-heads: 32
vocabulary: 49152
context-length: 8192
tied-embeddings: yes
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
norm-placement:
connection:
# Pretraining
training-tokens: 1.1e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "2M tokens"
precision: bf16
multi-token-prediction:
data: "A four-stage mixture of English web text (FineWeb-Edu, DCLM), code (StarCoderData, then Stack-Edu with StarCoder2 notebooks) and mathematics (OpenWebMath, InfiMM-WebMath, InfiWebMath-3+, FineMath 4+, AugGSM8K), with Cosmopedia v2 synthetic text at 4% in the final stage; the final decay stage takes mathematics to 14% and code to 24% of the mixture."
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**SmolLM2-1.7B** is Hugging Face's dense decoder-only Transformer language model of 1,711,376,384 parameters, released with open weights under the Apache 2.0 licence. Its 24 blocks have a width of 2,048 and use [[Multi-head attention]] with 32 query heads and 32 key and value heads, a [[SwiGLU]] feed-forward block of width 8,192 and [[RMSNorm]] normalization; positions enter through [[RoPE]], and the input and output embeddings are tied over a vocabulary of 49,152 tokens. It was pretrained on 11T tokens in four stages — web text from FineWeb-Edu and DCLM, then code from StarCoderData and Stack-Edu, then mathematics — on 256 H100 GPUs with the nanotron framework, with the [[AdamW]] optimizer and the [[Warmup-stable-decay]] schedule; the context was then extended from 2k to 8k tokens with a RoPE value of 130k, which the released configuration carries. Supervised fine-tuning on SmolTalk and [[Direct preference optimization]] on [[UltraFeedback]] produce the instruct variant, which is a separate checkpoint; the entry describes the released base model.

```quote
In this paper, we document the development of SmolLM2, a state-of-the-art “small” (1.7 billion parameter) language model (LM). [...] To attain strong performance, we overtrain SmolLM2 on ˜11 trillion tokens of data using a multi-stage training process that mixes web text with specialized math, code, and instruction-following data. [...] To support long-context applications, we followed standard practice (Gao et al., 2024) and extended the context length from 2k to 8k tokens, by taking an intermediate checkpoint from stage 4 (before the final 75 billion tokens of training) and continuing training with a different data mixture and a RoPE value of 130k.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights and of Table 6 of the report, which agree on the 24 layers, the width 2,048, the feed-forward width 8,192 and the 32 attention heads. The report gives the vocabulary as 49,152 tokens (Section 4.1), which the configuration's `vocab_size` records, and the sequence length as 2,048 before the extension to 8k tokens (Table 6); the released configuration gives `max_position_embeddings` 8,192, the context the model was trained up to in Section 4.6, which `context-length` records.
- The parameter count is the total of the safetensors metadata of the released weights, 1,711,376,384 in bfloat16; the report and the model card round it to 1.7B. The head dimension is not stated by any source; it is the width 2,048 divided by the 32 heads, which the entry leaves out of the properties.
- The configuration has `num_key_value_heads` 32, so every query head has its own key and value head: the token mixer is [[Multi-head attention]], not grouped-query attention. The report says the 360M and 135M siblings of Section 6 use grouped-query attention in place of it.
- The configuration names `silu` as the hidden activation, and the weights hold a `gate_proj` per block: the feed-forward block is the gated unit of [[SwiGLU]], which Table 6 of the report names.
- The only normalization setting of the configuration is `rms_norm_eps`, and the entry takes [[RMSNorm]] from it. No source states where the normalization stands relative to each block, whether queries and keys are normalized, or the residual connections, so `norm-placement`, `qk-norm` and `connection` are left empty.
- Table 6 of the report gives the RoPE value as 10,000, which describes the pretraining before the extension; Section 4.6 raises the RoPE value to 130k for the 8k context, and the released configuration records `rope_theta` 130,000. The entry names [[RoPE]] as the positional encoding and gives the released value here.
- `training-tokens` gives 1.1e13, the 11 trillion tokens of the report (Abstract, Section 4), approximately two epochs on the collected datasets. The pretraining batch size is the 2M tokens per batch of Table 6; the learning-rate schedule is the warmup-stable-decay schedule of Section 4.1, with a 2,000-step warmup, a peak learning rate of 5e-4 and a decay to zero over the last 10% of the steps. The optimizer is AdamW with ($\beta_1$, $\beta_2$) = (0.9, 0.95). The precision is the bfloat16 of the released weights and of the model card; no source states the precision the training ran at.
- The released repository is the pretrained base model. The instruct variant is a separate checkpoint, post-trained by supervised fine-tuning on SmolTalk for 2 epochs and then [[Direct preference optimization]] on UltraFeedback for 2 epochs with a beta of 0.5 (Sections 5.1-5.3); supervised fine-tuning has no entry in the `rl-algorithm` or `loss` families, so `post-training` names the preference step and the body names the fine-tuning. No source states a reasoning mode, so `reasoning-mode` is left empty.
- The licence is the `license` field of the model card, Apache 2.0. `released` is the day the repository of the released weights was created on Hugging Face, 2024-10-30; the report was submitted on 4 February 2025.