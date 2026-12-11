---
type: definition
kind: object
family: trained-model
summary: DeepSeek's hybrid-reasoning 671B-parameter Mixture-of-Experts language model, 37B parameters active per token, released with open weights under the MIT licence.
axis: architecture
source: "[[deepseek2024deepseekv3]]"
locator: "Section 2.1, Section 3.3, Section 4.1, Section 4.2, Section 4.3, Section 5"
# Release
developer: DeepSeek
released: "2025-08"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-V3.1/raw/main/config.json
# Size
parameters: 6.71e11
active-parameters: 3.7e10
layers: 61
width: 7168
ffn-width: 18432
head-dimension: 192
attention-heads: 128
key-value-heads: 128
vocabulary: 129280
context-length: 163840
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.48e13
optimizer: "[[AdamW]]"
batch-size: "3072 to 15360 sequences of 4K tokens"
precision: fp8
multi-token-prediction: true
data: "Multilingual corpus in which English and Chinese form the majority, with an enhanced ratio of mathematical and programming samples; the individual datasets are not listed"
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
review: draft
---

**DeepSeek-V3.1** is a Mixture-of-Experts language model with 671 billion parameters, of which 37 billion are activated for each token, released with open weights by DeepSeek in August 2025. It is a hybrid model that answers in a thinking mode or in a non-thinking mode, chosen by the chat template, and it was post-trained from the DeepSeek-V3.1-Base checkpoint, which the model card describes as the original V3 base checkpoint extended to a long context in two phases following the DeepSeek-V3 report: the 32K phase trained on 630B tokens and the 128K phase on 209B tokens. Its architecture is that of DeepSeek-V3, as its model card states: 61 Transformer blocks of width 7168, each holding [[Multi-head latent attention]] with 128 heads and a per-head dimension of 192 (128 content plus 64 decoupled rotary), rotary position embeddings extended by [[YaRN]] to a context the configuration states as 163840 tokens, though the model card gives 128K, and [[RMSNorm]] layers, with untied input and output embeddings. The first three blocks hold a feed-forward network of width 18432 with the [[SiLU]] activation; all other blocks hold a DeepSeekMoE layer of 256 routed experts of width 2048, of which 8 act on each token under [[Auxiliary-loss-free load balancing]], plus 1 shared expert that acts on every token. The base model was pretrained on 1.48 trillion tokens with the [[AdamW]] optimizer, a batch size raised from 3072 to 15360 sequences of 4K tokens, a fine-grained FP8 mixed-precision framework, and a multi-token prediction objective of depth 1; post-training is supervised fine-tuning on 1.5M instruction instances and reinforcement learning with [[Group relative policy optimization]], with the reasoning data distilled from an internal DeepSeek-R1 model.

```quote
We present DeepSeek-V3, a strong Mixture-of-Experts (MoE) language model with 671B total parameters with 37B activated for each token. To achieve efficient inference and cost-effective training, DeepSeek-V3 adopts Multi-head Latent Attention (MLA) and DeepSeekMoE architectures, which were thoroughly validated in DeepSeek-V2. [...] We set the number of Transformer layers to 61 and the hidden dimension to 7168. [...] We substitute all FFNs except for the first three layers with MoE layers. Each MoE layer consists of 1 shared expert and 256 routed experts, where the intermediate hidden dimension of each expert is 2048. Among the routed experts, 8 experts will be activated for each token, and each token will be ensured to be sent to at most 4 nodes. The multi-token prediction depth D is set to 1, i.e., besides the exact next token, each token will predict one additional token.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`; the model card says that the model structure of DeepSeek-V3.1 is the same as that of DeepSeek-V3, and the report states the same numbers for DeepSeek-V3. The configuration's `qk_rope_head_dim` of 64 together with `qk_nope_head_dim` of 128 gives the head dimension of 192; the report names the two parts separately (the per-head dimension `d_h` of 128 and the decoupled per-head dimension `d_h^R` of 64, as code), and the configuration's `intermediate_size` of 18432 is the width of the feed-forward block of the first three dense layers, while one expert has `moe_intermediate_size` 2048.
- The configuration's `max_position_embeddings` is 163840, which the entry reads as the `context-length`; the model card gives the context length as 128K, and the report says that the context window was extended "from 4K to 32K and then to 128K" and that the model handles "inputs up to 128K in length" (both in Section 4.3), without stating 163840 as a number. The two figures disagree: the configuration's value is 1.25 times the card's 128K, and no source says why.
- `norm-placement` is left empty: the report states that DeepSeek-V3, as DeepSeek-V2, employs additional RMSNorm layers after the compressed latent vectors (Section 4.2), but it does not say where the normalization layers stand relative to the blocks, and the model card does not say it either.
- The three first layers are dense feed-forward blocks (`first_k_dense_replace: 3`), and every later layer is a mixture-of-experts layer (`moe_layer_freq: 1`), so `dense-layers` counts 3.
- The configuration of the released weights also carries the FP8 quantization of the weights (`quantization_config` with `fmt: e4m3` and `scale_fmt: ue8m0`); the model card says the model is trained with the UE8M0 FP8 scale format on both weights and activations, and the report validates FP8 training on two smaller model scales.
- The report quotes the source's symbols `n_h` (attention heads), `d_h` (per-head dimension), `d_c` (KV compression), `d_c'` (query compression), `d_h^R` (decoupled per-head dimension), `D` (multi-token prediction depth) and `N_s`, `N_r`, `K_r` (shared, routed and activated experts); the entry names them in words rather than translating them, because none has a wiki-wide symbol.
- `precision: fp8` is what the model card and the report state for the training of the base model: a fine-grained FP8 mixed-precision framework, with the embedding, output head, MoE gating, normalization and attention operators kept at their original precision. The report's validation of FP8 against a BF16 baseline was done on two model scales of about 16B and 230B parameters, not on the full run.
- The release date is not stated in the report or the model card; the entry dates it from the release of DeepSeek-V3.1 on Hugging Face in August 2025.
- The pretraining numbers — 1.48 trillion tokens, the AdamW optimizer with its hyper-parameters, the batch-size schedule, the FP8 framework and the multi-token prediction objective — are those of the DeepSeek-V3 base model, which the model card says DeepSeek-V3.1-Base is built on; the V3.1 release adds two context-extension phases of 630B and 209B tokens on top of it, which the entry does not count in `training-tokens`.
- The router of the experts scores each expert with a sigmoid affinity, sends each token to the 8 routed experts with the highest affinity plus a bias that is adjusted at the end of each training step to balance the load, and normalizes the selected affinities into the gating values; the report calls this the auxiliary-loss-free load balancing strategy, and the entry links it in `routing`.
- The entry has no `schedule` link: the learning-rate schedule of the pretraining — a linear warmup to $2.2\times 10^{-4}$, a constant phase until 10T tokens, a cosine decay to $2.2\times 10^{-5}$ and two constant phases at the end — is specific to this run and matches no entry of the catalogue.
- `qk-norm` is left empty: the report and the model card do not say whether the queries and keys are normalized before their product.
