---
type: definition
kind: object
family: trained-model
summary: "NVIDIA's open-weight hybrid Mamba-2, self-attention and feed-forward language model of April 2025, with 118 layers of width 8192 and 56.3 billion parameters, pretrained on 20 trillion tokens in FP8."
axis: architecture
source: "[[nvidia2025nemotron]]"
locator: "Section 2.1, Table 1; Section 2.3; Section 2.4"
# Release
developer: NVIDIA
released: "2025-04-14"
open-weights: true
license: NVIDIA Internal Scientific Research and Development Model License
modalities: text
config: https://huggingface.co/nvidia/Nemotron-H-56B-Base-8K/raw/main/config.json
# Size
parameters: 56324350464
layers: 118
width: 8192
ffn-width: 32768
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 131072
context-length: 8192
tied-embeddings: false
# Attention
token-mixer: ["[[Mamba-2]]", "[[Grouped-query attention]]"]
layer-pattern: "10 self-attention layers out of 118, evenly dispersed; the configuration's pattern is M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M-, with M a Mamba-2 layer, * an attention layer and - a feed-forward layer"
positional-encoding: "[[NoPE]]"
qk-norm:
# Feed-forward
activation: "[[Squared ReLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2e13
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "768 sequences of 8192 tokens, 6291456 tokens per batch"
precision: [fp8, bf16]
multi-token-prediction:
data: "English web crawl of 6.3 trillion tokens (4.4 trillion real, 1.9 trillion rephrased synthetic), math, code and academic data, synthetic SFT-style data, and multilingual text in nine languages, in four phases: a diverse mixture first, high-quality datasets from 60% of the tokens, and the last 380 billion tokens in a fourth phase"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Nemotron-H-56B-Base** is NVIDIA's open-weight hybrid language model of April 2025, the large model of the Nemotron-H family: a stack of 118 blocks in which most token mixers are [[Mamba-2]] layers that perform constant computation and keep constant memory per generated token, 10 of them [[Grouped-query attention]] layers with 64 query heads and 8 key and value heads of dimension 128, and the rest dense feed-forward blocks of width 32,768 with the [[Squared ReLU]] activation, at a hidden width of 8,192; the [[NoPE]] stack carries no positional encoding, every block is followed by its own [[RMSNorm]] before the mixer and wrapped in a [[Residual connection]], and the input embedding and the output layer are untied, over a vocabulary of 131,072 tokens and a context of 8,192 tokens. It has 56.3 billion parameters in all. It was the first Nemotron model fully pre-trained with an FP8-based recipe: all linear layers in FP8 with E4M3 weights and activations and E5M2 gradients, except the first and last 4 layers in BF16, on 20 trillion tokens of curated and synthetic text and code in four data phases, with [[AdamW]] and a peak learning rate of $4 \times 10^{-4}$ decaying along [[Cosine decay]] to 1% of the peak. The released checkpoint is BF16, and NVIDIA released the base weights, not an instruction-tuned model.

```quote
Nemotron-H models consist of a mixture of Mamba-2 (Dao & Gu, 2024), self-attention, and FFN layers as summarized in Figure 2 and Table 1. [...] This amounts to 4 self-attention layers (out of 52 layers) for Nemotron-H-8B and 10 for Nemotron-H-56B (out of 118 layers). The rest of the layers consist of an even split between FFN and Mamba-2 layers. [...] We also use RMSNorm (Zhang & Sennrich, 2019) for normalization, separate embedding and output layer weights, and no dropout. We do not use bias weights for linear layers. We include a residual skip connection around each Mamba-2, self-attention, and FFN layer in the architecture.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`; it agrees with Table 1 of the report on the 118 layers, the width of 8,192, the FFN width of 32,768, the 64 query heads and the 8 key-value heads. It gives what the table does not: the vocabulary of 131,072 tokens, the untied input and output embeddings, the head dimension of 128, the context of 8,192 tokens and the pattern of the layers.
- The report does not state the total parameter count; the name 56B is NVIDIA's. The released safetensors index gives 112,648,700,928 bytes, which at the two bytes of BF16 is 56,324,350,464 parameters — the count the Hugging Face API reports for the repository — and the model card says "This model has 56B model parameters". The entry gives the exact count.
- The configuration's `hybrid_override_pattern` is `M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M*-M-M-M-M-M-`, with `M` a Mamba-2 layer, `*` an attention layer and `-` a feed-forward layer: 54 Mamba-2 layers, 10 attention layers and 54 feed-forward layers, which agrees with the report's 10 of 118 and its even split between FFN and Mamba-2 layers.
- `head-dimension` is the configuration's `attention_head_dim` of 128 for the attention layers; the report gives the head dimension of the Mamba-2 layers, 64, which the configuration carries as `mamba_head_dim`, and no property of the family names it.
- The report states that no position embeddings are used. The entry links [[NoPE]], the catalogue's entry for that choice, which is stated for decoder-only Transformers; here only 10 of the 118 layers are attention layers, and the Mamba-2 layers carry no explicit position information either.
- The report does not mention QK-norm, and the configuration carries no key of that kind, so `qk-norm` is empty. The report states that [[RMSNorm]] is used for normalization but not where it stands relative to a block, so `norm-placement` is empty; the released `NemotronHBlock` applies its norm before the mixer and adds the residual, which is the `pre` placement of the other Nemotron entries.
- All 54 feed-forward layers are dense: the model has no experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are empty.
- The optimizer is not named: the report states weight decay of 0.1 and 0.9 and 0.95 for the two Adam moments, which the entry reads as [[AdamW]]; the schedule is the report's cosine decay to 1% of the peak after a 25-billion-token warmup, which the entry links as [[Cosine decay]]; the warmup is not a property of the family and so is left out.
- The precision is the report's FP8 for the linear layers with the first and last 4 layers in BF16; the released checkpoint is BF16, which the report does not state.
- The release date, the licence, the open weights, the text modality and the context length of 8K are those of the model card of the released weights, [NVIDIA-Nemotron-H-56B-Base-8K](https://huggingface.co/nvidia/Nemotron-H-56B-Base-8K); the card gives the licence's full name as the NVIDIA Internal Scientific Research and Development Model License, under which the weights are for research and development only. The card dates the model October 2024 to March 2025 with a data cutoff of September 2024.
- The entry describes the released base checkpoint. NVIDIA later distilled it into Nemotron-H-47B-Base (Section 3), built Nemotron-H-56B-VLM on it (Section 4) and post-trained Nemotron-H Reasoning models (Section 5); none of those is this entry, and the report states no post-training of the 56B base checkpoint itself, so `post-training`, `reasoning-mode` and `distilled-from` are empty. The report describes no multi-token prediction, so `multi-token-prediction` is empty.
- The report's 20 trillion tokens are the base model's pretraining horizon; `training-tokens` gives 20 trillion.