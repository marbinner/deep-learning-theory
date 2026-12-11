---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's open-weight, natively multimodal mixture-of-experts model of October 2026, with 1.05 trillion parameters, 52 billion active on a token, 128 routed experts and a one-million-token context."
axis: architecture
source: "[[Mistral Large 4 technical report]]"
locator: "Abstract; Sections 2.2–4.5"
# Release
developer: Mistral AI
released: "2026-10"
open-weights: true
license: Mistral Ecosystem Open-Weight License
modalities: [text, image]
config: https://huggingface.co/mistralai/Mistral-Large-4-1T-A52B/raw/main/config.json
# Size
parameters: 1.05e12
active-parameters: 5.2e10
layers: 72
width: 6144
ffn-width: 6144
head-dimension: 128
attention-heads: 64
key-value-heads: 64
vocabulary: 204800
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: ["[[DeepSeek Sparse Attention]]", "[[Multi-head latent attention]]"]
layer-pattern: "All 72 layers use DeepSeek sparse attention with the top 2,048 keys; 44 layers run their own indexer and 28 share one indexer with the former sliding-window layers of their group; 9 layers, from the 40th, reuse the latent KV cache of the 36th block; every fourth layer is NoPE"
positional-encoding: ["[[RoPE]]", "[[YaRN]]", "[[NoPE]]"]
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 128
active-experts: 4
shared-experts: 1
routing: "[[DeepSeekMoE]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule:
batch-size: "40M, 80M, 160M (the batch-size schedule of Section 2.3.1; no unit is given)"
precision: [fp8]
multi-token-prediction:
data: "A mixture of multilingual and multimodal data of web pages, source code and scientific and technical documents, almost all formatted as interleaved text–image chunks; a two-phase curriculum, with 65% of training on a broad mixture of domains and languages and 35% rebalanced toward higher-quality, STEM-focused data, the sequence length rising from 4K to 40K tokens in the second phase"
# Post-training
post-training: "[[REINFORCE]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Mistral Large 4** (ML4, also called *Le Chonk*) is Mistral AI's natively multimodal mixture-of-experts Transformer, released with open weights in October 2026, with about 1.05 trillion parameters in all and 52 billion of them acting on a token. Its 72 blocks have a residual-stream width of 6144 and 64 attention heads whose queries and keys are 128-dimensional. Every block is a [[DeepSeek Sparse Attention|DeepSeek sparse attention]] block: each query attends over the 2,048 preceding key-value entries with the largest indexer score, and the keys and values are expanded from one latent of rank 512 per block, as in [[Multi-head latent attention]]. Each block normalizes its input with [[RMSNorm]] before its attention and before its feed-forward layer, and adds the output of each to the input ([[Residual connection]]). The first block has a dense feed-forward layer of width 24,576, and each of the other 71 is a mixture of experts with one shared and 128 routed experts of width 6144, of which four act on a token; every feed-forward layer is a gated [[SwiGLU]] unit, and the mixture is balanced by a load-balancing loss computed over each expert-parallel group. The released model is the result of attention surgery on the end-of-phase-1 checkpoint, before the second phase of pretraining: the sliding windows and the cross-layer sharing of the first design were removed, 44 of the 72 blocks run an indexer of their own while 28 share a single indexer among the former sliding-window layers of their group, and nine blocks from the 40th reuse the latent key-value cache of the 36th block.

Positions are encoded by [[RoPE]] in three blocks of every four, with learnable rotary frequencies (LeRoPE) in place of the fixed [[YaRN]] scaling tried for phase 2, while every fourth block has no positional encoding at all; a learned per-head scaling of the queries, whose factor depends on the position of the token, accompanies them (SSMax). Images enter through a 1.6-billion-parameter Pixtral-style vision encoder trained from scratch, frozen through pretraining and unfrozen only for supervised fine-tuning, whose 2 × 2 patch merger and MLP projector map them into the text stream. The model was pretrained on 3,840 NVIDIA GB200 GPUs for 45 days on a mixture of web pages, source code and scientific documents, in two phases: the first 65% of training broad across domains and languages, the second 35% rebalanced toward higher-quality and STEM-focused data, with the sequence length raised from 4K to 40K tokens. Pretraining used [[AdamW]] with both betas at 0.975. The model was then post-trained by supervised fine-tuning, by reinforcement learning with a CISPO-style [[REINFORCE]] loss on agent-authored verifiable environments, and by multi-teacher on-policy distillation, which leaves one model with high, medium and low reasoning-effort modes.

```quote
We introduce Mistral Large 4 (ML4), a 52B active, 1T total parameter multimodal mixture-of-experts model designed for reasoning and long-horizon agentic tasks.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights: 72 layers, a hidden size of 6144, 64 query heads, a query and key width of 128 (`qk_head_dim`) and a value width of 128 (`v_head_dim`), a vocabulary of 204,800 tokens, a maximum of 1,048,576 positions, 128 routed and one shared expert of width 6144, four active experts, one dense layer of width 24,576 and no tied embeddings. The file's `head_dim` is 64, which its configuration code sets to the RoPE slice of each query and key, not to the head dimension.
- Keys and values are not kept per head: each block compresses them into one latent of rank 512 (`kv_lora_rank`) plus a 64-dimensional RoPE slice, from which 64 key and value heads are expanded (`num_key_value_heads`). The configuration's `kv_source_layers` makes the blocks at positions 40, 44, …, 72 reuse the latent cache of the 36th block, which is the YOCO sharing that the report says was kept in the second half (Section 3.2.2), and its `indexer_types` marks 28 blocks as sharing the single indexer of their group, which the report says the former sliding-window layers from layer 16 on do (Section 3.2.3). Its `no_rope_layers` marks 18 blocks, every fourth, as NoPE.
- The configuration sets YaRN with factor 2048 over an original window of 512 positions, and [the implementation that the Transformers library carries for this architecture](https://github.com/huggingface/transformers/blob/main/src/transformers/models/mistral_large4/modeling_mistral_large4.py) initializes the inverse frequencies from that and multiplies them by a learned exponential (the report's LeRoPE); it scales each head's queries by a learned coefficient times the logarithm of the position plus a learned bias (SSMax, Section 3.2.1). The report does not name YaRN in the released architecture: it describes YaRN as one of the variants tried in surgery and LeRoPE as the one adopted, and the configuration describes the released weights.
- The feed-forward layers are gated: the configuration's `hidden_act` is `silu` and each layer applies the SiLU of a gate projection to an up projection before a down projection, so the unit as a whole is [[SwiGLU]] with [[SiLU]] as its gate. That implementation normalizes before each sub-block and adds the residual after it, so `norm-placement` is `pre` and the connection is the [[Residual connection]]; neither the report nor the model card states either.
- The model card gives 1 trillion parameters and 49 billion active parameters per token, or 52 billion including the embeddings and the output layer, and the report's abstract gives 52B active and 1T total. The documentation table of the model gives 1,050 billion parameters and 52 billion active, which are the values of this entry. The card also gives 3,800 NVIDIA Grace Blackwell GPUs where the report gives 3,840 GB200 GPUs.
- The release post calls the model *Le Chonk* (mistral.ai/news/mistral-large-4-oss, published 2026-10-29), and the model card describes a Pixtral-style vision encoder that handles variable image sizes and aspect ratios; the configuration names the vision encoder's `model_type` as `pixtral`, with a hidden size of 2048, 30 layers, 16 heads and 14-pixel patches. The report gives the encoder 1.6B parameters, 8T training tokens and images of up to 1540 × 1540 pixels.
- The report states FP8 tensor cores for training, and the configuration quantizes the released checkpoint to FP8. It does not state the number format of the master weights, so `precision` names FP8 alone.
- Neither the report nor the configuration gives a total number of pretraining tokens or the shape of the learning-rate schedule: the report ramps the batch size up from 1× to 4× a predicted batch size in stages and rescales the learning rate at each stage by a factor that it tunes empirically without giving it. The entry's `batch-size` gives that ramp-up as the 40M, 80M and 160M schedule of Section 2.3.1, the numbers the report gives, with no unit in the sentence. `training-tokens` and `schedule` are therefore left empty.
- The report does not mention training the model to predict more than the next token. The DSpark draft head is a separate module trained on 70B tokens for speculative decoding (Section 6), and the report does not call it multi-token prediction, so `multi-token-prediction` is left empty.
- The pretraining optimizer is [[AdamW]] with both betas at 0.975 (Section 2.3), and the reinforcement-learning updates use Muon (Section 4.4). The post-training names [[REINFORCE]] because the reinforcement-learning loss is a CISPO-style REINFORCE loss with clipped importance weights and group-relative advantages (Section 4.4.1); the weights were then distilled on-policy from three teachers into one model (Sections 4.5.1–4.5.2). The high-effort teacher is the initialization checkpoint itself and the medium- and low-effort teachers are checkpoints of the same model, so `distilled-from` is left empty. CISPO and LeRoPE have no entry of the catalogue, so no property or link names them.

## Sources

The entry rests on the technical report of the model, [[Mistral Large 4 technical report]], and on the configuration file of the released weights, whose address is in `config`. The model card of the released weights gives the licence, the parameters that include the embeddings and the output layer, and the vision encoder; the release post of 2026-10-29 gives the release date and the name *Le Chonk*.