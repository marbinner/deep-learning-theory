---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's open-weight multimodal mixture-of-experts language model of December 2025, with 675 billion parameters in all and 41 billion active."
axis: architecture
source: "[[Mistral Large 3 model card]]"
locator: "The opening paragraph and Key Features"
# Release
developer: Mistral AI
released: "2025-12-02"
open-weights: true
license: Apache 2.0
modalities: [text, image]
config: https://huggingface.co/mistralai/Mistral-Large-3-675B-Instruct-2512/raw/main/params.json
# Size
parameters: 6.75e11
active-parameters: 4.1e10
layers: 61
width: 7168
ffn-width: 4096
head-dimension: 192
attention-heads: 128
vocabulary: 131072
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
# Feed-forward
experts: 128
active-experts: 4
shared-experts: 1
dense-layers: 3
# Residual stream
# Pretraining
# Post-training
reasoning-mode: none
review: draft
---

**Mistral Large 3** is Mistral AI's open-weight multimodal mixture-of-experts language model of December 2025, with 675 billion parameters in all and 41 billion active, trained from scratch on 3000 NVIDIA H200 GPUs. Its 61 blocks have a width of 7168 and use [[Multi-head latent attention]], which [[ma2026irminsul]] names among the deployed models that use it, with 128 query heads of dimension 192, a query compression rank of 1536 and a key-value compression rank of 512, with rotary position embeddings that the released configuration extends with YaRN. The first three blocks hold a dense feed-forward network of width 16384; the other 58 are mixture-of-experts blocks with one shared expert and 128 routed experts of width 4096, of which four act on each token. A 2.5-billion-parameter vision encoder of 48 blocks, width 1664 and patch size 14 gives the model its image input. The model card states a context window of 256k tokens, which is 262,144 tokens, the `max_seq_len` of the base checkpoint's configuration.

```quote
From our family of large models, **Mistral Large 3** is a state-of-the-art general-purpose **Multimodal granular Mixture-of-Experts** model with **41B active parameters** and **675B total parameters** trained from the ground up with 3000 H200s.
[...]
Mistral Large 3 consists of two main architectural components:
- **A Granular MoE Language Model with 673B params and 39B active**
- **A 2.5B Vision Encoder**
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, `params.json`, which the repository publishes in place of a `config.json`. The model card gives the totals of 675 billion parameters, 41 billion active, and a 2.5-billion-parameter vision encoder; the configuration gives the depth, width, head counts, expert counts, vocabulary and context length. The entry follows the configuration where the two differ.
- The configuration gives the longest sequence as `max_seq_len` 262,144 in the base checkpoint's file and as `max_position_embeddings` 294,912, which is 8192 positions scaled by the YaRN factor of 36; the instruct checkpoint's file gives the latter alone. The card states a 256k context window, so the entry uses 262,144.
- The card gives the language model as 673B parameters with 39B active and the vision encoder as 2.5B, while its headline gives 675B total and 41B active for the whole model. The entry uses the headline totals.
- The configuration's `q_lora_rank`, `kv_lora_rank`, `qk_nope_head_dim` and `qk_rope_head_dim`, and the released index's tensors `wq_a`, `wq_b`, `wkv_a_with_mqa` and `wkv_b`, are those of [[Multi-head latent attention]]: the queries and the keys and values are compressed into low-rank latents. The entry leaves `key-value-heads` empty, as for a latent attention, because the keys and values are not held in separate per-head tensors; the configuration's `n_kv_heads` is 128.
- The released index's `q_a_norm` and `kv_a_norm` tensors normalize the compressed queries and the compressed keys and values after their projections, not the queries and keys before their product, so the entry leaves `qk-norm` empty.
- The entry leaves `activation`, `normalization`, `norm-placement`, `connection`, `routing`, `layer-pattern` and every pretraining property empty: neither the card nor the configuration names them. The released index has three-matrix feed-forward blocks (`w1`, `w2`, `w3`) and per-block `attention_norm` and `ffn_norm` tensors, but no published source names the activation function, the normalization layer or where it stands.
- The card releases the instruct weights in FP8, with BF16 and NVFP4 checkpoints also published; the entry's `precision` is the number format of training, which no source states, so it is left empty.
- The card calls the model instruction fine-tuned, and the announcement says a reasoning version is still to come, so `reasoning-mode` is none. The catalogue has no entry in the `rl-algorithm` or `loss` families for supervised fine-tuning, so `post-training` is left empty.
- The release day is the date of the announcement of the Mistral 3 family; the card itself gives only the month in the checkpoint's name, 2512. The model card and the announcement are not on arXiv, so they are cited by their addresses: the card at `https://huggingface.co/mistralai/Mistral-Large-3-675B-Instruct-2512` and the announcement at `https://mistral.ai/news/mistral-3`. [[ma2026irminsul]] names the model among those that use multi-head latent attention and links its model card.
