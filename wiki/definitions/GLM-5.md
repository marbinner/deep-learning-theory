---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's 744-billion-parameter open-weight mixture-of-experts language model with DeepSeek sparse attention, of February 2026."
axis: architecture
source: "[[glm2026glm5]]"
locator: "Section 2.1; Table 10"
# Release
developer: "Zhipu AI"
released: "2026-02"
open-weights: true
license: "MIT"
modalities: text
config: https://huggingface.co/zai-org/GLM-5/raw/main/config.json
# Size
parameters: 7.44e11
active-parameters: 4.0e10
layers: 78
width: 6144
ffn-width: 2048
head-dimension:
attention-heads: 64
key-value-heads:
vocabulary: 154880
context-length: 202752
tied-embeddings: false
# Attention
token-mixer: "[[DeepSeek Sparse Attention]]"
layer-pattern: "DSA in all layers"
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
connection:
# Pretraining
training-tokens: 2.85e13
optimizer: "[[Muon]]"
schedule: "[[Cosine decay]]"
batch-size:
precision:
multi-token-prediction: true
data: "Web pages, code, and mathematics and science text; mid-training adds issue-pull-request pairs and long-context documents."
# Post-training
post-training: ["[[Group relative policy optimization]]"]
reasoning-mode: switchable
distilled-from:
review: draft
---

**GLM-5** is Zhipu AI's open-weight decoder-only language model, a mixture of experts with 744 billion parameters in all and 40 billion active on one token. Its 78 blocks, the first 3 of them dense, have a hidden size of 6144; each of the 75 mixture-of-experts blocks routes a token to 8 of 256 experts of width 2048, next to one shared expert, and its attention is [[DeepSeek Sparse Attention]], which selects the 2,048 most relevant key-value entries with a lightning indexer and attends over them instead of over the whole context. The model has a vocabulary of 154,880 tokens and a context of 202,752 tokens, and it predicts more than one next token: 3 multi-token-prediction layers share their parameters. Pretraining and mid-training used 28.5 trillion tokens with the [[Muon]] optimizer; after a warmup to 2e-4, the learning rate followed a [[Cosine decay|cosine decay]] to 4e-5 in pretraining and a linear decrease from 4e-5 to 1e-5 in mid-training. Post-training was supervised fine-tuning, then Reasoning RL, Agentic RL and General RL with [[Group relative policy optimization]], then on-policy cross-stage distillation.

```quote
[...] This results in a 744B parameter model (40B active parameters), doubling the total size of GLM-4.5, which utilized 355B total and 32B active parameters.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, except the parameter count, which the configuration does not give and the report does. The report's Section 2.1 says that GLM-5 reduces its layer count to 80, while its Table 10 gives 3 dense and 75 mixture-of-experts layers, 78, which the configuration gives too (`num_hidden_layers` 78 with `first_k_dense_replace` 3). The entry takes 78, the depth of the released weights, and the quote above keeps only the parameter sentence of the passage that states 80.
- The report's Table 10 counts 744B parameters including the multi-token-prediction layers but not the word embeddings and the output layer, and Section 5 calls the model 750B; the model card of the released weights lists a model size of 754B parameters. The entry takes the 744B of the architecture table.
- The feed-forward width is that of one expert, 2048 (`moe_intermediate_size`); the three dense layers have an intermediate width of 12288 (`intermediate_size`, and Table 10's dense intermediate dimension).
- `key-value-heads` is left empty because the attention is multi-head latent attention, which keeps a 576-dimensional key-value cache (a 512-dimensional KV LoRA, `kv_lora_rank`, and a 64-dimensional rotary part, `qk_rope_head_dim`) rather than one key and value head per group; the configuration's `num_key_value_heads` of 64 equals the number of query heads. `head-dimension` is left empty because the report's Table 10 gives a QK head dimension of 192 and a V head dimension of 256, and the configuration adds a 64-dimensional rotary part to the queries and keys (`qk_head_dim` 256); the single width of one head that the property asks for is not stated.
- The report does not name the activation, the normalization, the positional encoding or the expert-routing scheme. They are read from the configuration: `hidden_act` is `silu`, `rms_norm_eps` is set, `rope_parameters` sets a rotary base of 1,000,000 and `qk_rope_head_dim` 64, and `topk_method` is `noaux_tc` with a sigmoid scoring function and one expert group, the auxiliary-loss-free routing of DeepSeek-V3.
- The report gives neither the batch size nor the number format of pretraining, nor the placement of the normalization layers or the form of the residual connection; the entry leaves those properties empty. It reports INT4 quantization-aware training in supervised fine-tuning and FP8 rollout inference in reinforcement learning, neither of which is the pretraining precision that the property records.
- The model is trained with multi-token prediction by 3 MTP layers that share their parameters (Section 2.1); the configuration gives `num_nextn_predict_layers` 1 for the released checkpoint.
- The release month is that of [the model card](https://huggingface.co/zai-org/GLM-5) of the released weights and of the first version of the report; the licence is the one the model card states.