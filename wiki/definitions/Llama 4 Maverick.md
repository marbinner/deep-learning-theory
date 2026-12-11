---
type: definition
kind: object
family: trained-model
summary: "Meta's open-weight multimodal mixture-of-experts model of April 2025, with 17 billion active of 401.6 billion parameters, 128 routed experts and a context of 1,048,576 tokens."
axis: architecture
source: "[[The Llama 4 herd]]"
locator: "Section \"Pre-training\""
# Release
developer: Meta
released: "2025-04-05"
open-weights: true
license: "Llama 4 Community License"
modalities: [text, image]
config: https://huggingface.co/meta-llama/Llama-4-Maverick-17B-128E/raw/main/config.json
# Size
parameters: 401583781376
active-parameters: 1.7e10
layers: 48
width: 5120
ffn-width: 8192
head-dimension: 128
attention-heads: 40
key-value-heads: 8
vocabulary: 202048
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: false
# Feed-forward
activation: "[[SwiGLU]]"
experts: 128
active-experts: 1
shared-experts: 1
routing: "[[Switch routing]]"
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 2.2e13
optimizer:
schedule:
batch-size:
precision: fp8
multi-token-prediction:
data: "A mix of publicly available and licensed data and information from Meta's products and services, including public posts from Instagram and Facebook and people's interactions with Meta AI; text, image and video, in 200 languages"
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Llama 4 Maverick** is Meta's open-weight, natively multimodal mixture-of-experts model, released on 5 April 2025, which takes text and images and generates text. It has 17 billion active parameters and 401,583,781,376 parameters in all. Its 48 blocks alternate a dense feed-forward block with a mixture-of-experts block that has 128 routed experts and one shared expert, each of width 8192; the dense blocks have width 16384. A token is sent to the shared expert and to one of the 128 routed experts, which is the top-1 selection of [[Switch routing]]. Every block carries [[Grouped-query attention]] with 40 query heads and 8 key and value heads of dimension 128 and [[RMSNorm]], and its feed-forward blocks use the gated SiLU activation of [[SwiGLU]]. Positions are encoded by [[RoPE]] in three of every four blocks, and the fourth carries no positional encoding. A vision encoder based on MetaCLIP, trained separately in conjunction with a frozen Llama model, feeds image tokens into the same backbone from pretraining, which is the early fusion that the report describes. The model was pretrained on about 22 trillion tokens of multimodal data in 200 languages and codistilled from Llama 4 Behemoth, then post-trained by lightweight supervised fine-tuning, online reinforcement learning and lightweight [[Direct preference optimization|direct preference optimization]].

```quote
As an example, Llama 4 Maverick models have 17B active parameters and 400B total parameters. We use alternating dense and mixture-of-experts (MoE) layers for inference efficiency. MoE layers use 128 routed experts and a shared expert. Each token is sent to the shared expert and also to one of the 128 routed experts.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which gives 48 layers, a hidden size of 5120, 40 query heads, 8 key and value heads, a head dimension of 128, an expert width of 8192, a dense feed-forward width of 16384, 128 routed experts with one active per token, a vocabulary of 202,048 tokens and a maximum of 1,048,576 positions. It agrees with the report on the 128 routed experts, the shared expert, the alternation of dense and mixture-of-experts layers, 17 billion active parameters and 400 billion total parameters.
- The official configuration file of the repository is behind the licence gate, so the numbers above were read from the ungated copy of the same file in `unsloth/Llama-4-Maverick-17B-128E-Instruct` on Hugging Face, which carries the same values; the `config` property gives the address of the official file.
- The parameter count is the exact total of the released tensors, 401,583,781,376, read from the Hugging Face API for `meta-llama/Llama-4-Maverick-17B-128E`; the model card [[Llama 4 model card]] gives 400 billion total parameters and does not say whether the vision encoder is counted in them.
- The release date, the licence, the input modalities and the pretraining token count are from the model card [[Llama 4 model card]], which also gives 17 billion activated and 400 billion total parameters and a context of one million tokens.
- The `dense-layers` property is left empty: it counts dense feed-forward blocks at the start of the stack, and here the dense and mixture-of-experts blocks alternate, so the 48 blocks hold 24 of each rather than an initial run of dense layers.
- The `layer-pattern` property is left empty because every block uses the same token mixer, grouped-query attention; the interleaving of rotary and non-rotary layers is described in the paragraph above and is not a change of token mixer. The configuration's `no_rope_layers` marks three layers of every four as carrying RoPE and the fourth as carrying none, and it turns on the attention-temperature scaling that the report calls iRoPE.
- The report does not state an optimizer, a learning-rate schedule or a batch size for pretraining, so those properties are left empty. It states FP8 precision for Llama 4 pretraining in the same paragraph in which it gives FP8 for Llama 4 Behemoth, and does not repeat the statement for Maverick alone.
- The report does not state where the normalization stands relative to each block, nor the residual connection, so `norm-placement` and `connection` are left empty; the configuration records only the RMSNorm epsilon.
- The model card gives the input modalities as multilingual text and image and the output as multilingual text and code; `modalities` gives the input.
- The post-training property lists only the methods that have an entry of the catalogue. The pipeline also has supervised fine-tuning and online reinforcement learning, and neither has an entry in the `rl-algorithm` or `loss` families, so they are described here and not linked.
- Llama 4 Behemoth, the teacher of the codistillation, has no entry of the `trained-model` family, written or planned, so `distilled-from` is left empty.
- The report gives 200 languages for pretraining and the model card lists 12 supported languages; the entry gives the pretraining figure in `data`.
