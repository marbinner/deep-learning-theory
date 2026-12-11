---
type: definition
kind: object
family: trained-model
summary: "NVIDIA's 550-billion-parameter open-weight mixture-of-experts hybrid Mamba-2 and attention language model of June 2026, with 55 billion active parameters and a context of up to 1,048,576 tokens."
axis: architecture
source: "[[nvidia2026ultra]]"
locator: "Section 2.1, Table 1; Sections 2.2 to 2.5"
# Release
developer: NVIDIA
released: "2026-06-04"
open-weights: true
license: "OpenMDW-1.1"
modalities: text
config: https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16/raw/main/config.json
# Size
parameters: 5.5e11
active-parameters: 5.5e10
layers: 108
width: 8192
ffn-width: 5120
head-dimension: 128
attention-heads: 64
key-value-heads: 2
vocabulary: 131072
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: ["[[Mamba-2]]", "[[Grouped-query attention]]"]
layer-pattern: "48 Mamba-2, 48 mixture-of-experts and 12 attention layers, with attention at layers 8, 15, 24, 33, 40, 49, 58, 65, 74, 83, 90 and 99"
positional-encoding:
qk-norm:
# Feed-forward
activation: "[[Squared ReLU]]"
experts: 512
active-experts: 22
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "3,072 sequences of 8,192 tokens (25.17 M tokens)"
precision: [fp4, bf16, fp8]
multi-token-prediction: true
data: "Crawled and synthetic text: web crawl, code, math, legal, Wikipedia, academic texts and multilingual data in 11 languages, in two phases of 15 trillion tokens biased to diversity and 5 trillion to quality, followed by a 33-billion-token long-context phase."
# Post-training
post-training: ["[[Group relative policy optimization]]", "[[Reinforcement learning from human feedback]]", "[[Reinforcement learning with verifiable rewards]]"]
reasoning-mode: switchable
distilled-from:
review: draft
---

**Nemotron 3 Ultra 550B-A55B** is an open-weight mixture-of-experts language model released by NVIDIA: a hybrid stack of 108 blocks in which 48 [[Mamba-2]] blocks and 48 mixture-of-experts blocks are paired, with 12 attention blocks inserted as global anchors, and 550 billion parameters in all, of which 55 billion act on one token. Its mixture-of-experts layers use LatentMoE: tokens are projected from the hidden width into a smaller latent space for routing and expert computation and projected back afterwards, which lets the model carry 512 routed experts in a layer and activate 22 of them per token, alongside one shared expert. Its attention layers have 64 query heads and 2 key-value heads of dimension 128, and the model carries two shared-weight multi-token-prediction heads, each a single attention layer followed by a single mixture-of-experts layer. It was pretrained in NVFP4 on 20 trillion text tokens with a warmup-stable-decay schedule, then post-trained with supervised fine-tuning, reinforcement learning with verifiable rewards and asynchronous GRPO, and multi-teacher on-policy distillation; the model card says conversational quality was further refined through RLHF. Its reasoning can be switched on and off in the chat template.

```quote
Nemotron 3 Ultra uses the same hybrid Mamba-Attention Mixture-of-Experts (MoE) architecture as Nemotron 3 Super (NVIDIA, 2026), extended to 550B total parameters with 55B active parameters per token. As with Nemotron 3 Super, we leverage LatentMoE (Elango et al., 2026) for MoE layers and native Multi-Token Prediction for inference acceleration with two heads during pre-training. Both MTP heads share the same parameters to enable robust autoregressive drafting as described in NVIDIA (2026) and consist of a single attention layer followed by a single MoE layer. The layer pattern and configuration for Nemotron 3 Ultra are shown in Figure 2 and Table 1, respectively.
```

## Remarks

- The release date, licence, open weights, text-only modality and the reasoning mode that the chat template switches are those of the model card ([NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16](https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16)).
- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`. It agrees with Table 1 of the report on the 108 layers, the width of 8192, the 64 query heads and 2 key-value heads of dimension 128, the expert hidden dimension of 5120, the 512 experts with 22 active and the 2,048-dimensional LatentMoE latent; it gives the vocabulary of 131,072 tokens and the untied input and output embeddings, which Table 1 does not list.
- The report says that the context was extended to 1M tokens and that the long-context phase trained at 1,048,576 tokens; the model card gives the context length as up to 1M tokens. The configuration of the released weights sets `max_position_embeddings` to 262,144, the default from which the card's long-context instructions raise the limit; the entry uses 1,048,576 as the maximum.
- The configuration gives `mlp_hidden_act` as `relu2`, which the entry reads as the squared rectifier; the report does not name the activation of the feed-forward blocks. The configuration's `layers_block_type` has 48 `mamba`, 48 `moe` and 12 `attention` entries, and no dense feed-forward block, so `dense-layers` is 0.
- The Ultra report says that the architecture is that of Nemotron 3 Super and that all pretraining hyperparameters that it does not list remain those of that report ([[nvidia2026nemotron]]). The Super report states RMSNorm, AdamW with weight decay 0.1 and betas 0.9 and 0.95, batches of 3,072 sequences of 8,192 tokens, and a sigmoid router with expert biasing and auxiliary-loss-free load balancing; the entry takes these from it. Its `routing` links that load-balancing rule, because the wiki has no entry for the grouped top-k router itself.
- The report gives 550 billion parameters in all and 55 billion active; the model card's file page counts 561 billion parameters in the safetensors, and the entry uses the report's number.
- The Super report says that the model omits positional embeddings, and the Ultra report describes no positional encoding, so the entry leaves `positional-encoding` empty. The configuration carries `rope_theta` 10000 and `partial_rotary_factor` 1.0, but neither report describes a rotary encoding.
- Table 1 lists two shared-weight MTP layers, and the report says that two heads share the same parameters during pretraining (Section 2.1); the configuration sets `num_nextn_predict_layers` to 1, the one shared MTP module that the report applies recursively for several draft steps (Section 3.4).
- The entry leaves `qk-norm` and `norm-placement` empty: neither report states them.
- The entry leaves `distilled-from` empty: the MOPD teachers are more than ten domain-specialized models and the report names none. The post-training links asynchronous GRPO and RLVR, which the report names, and RLHF, which the model card says refined conversational quality; supervised fine-tuning and multi-teacher on-policy distillation have no entry of the catalogue.
- The entry's `precision` lists fp4, bf16 and fp8: the report says that the model was trained with the NVFP4 recipe and that the final 15% of the network, Mamba output projections, latent projections, QKV and attention projections, MTP layers and embeddings were kept in higher precision; the model card says most linear layers use NVFP4 and the rest BF16 or MXFP8.
