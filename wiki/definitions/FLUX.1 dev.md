---
type: definition
kind: object
family: trained-model
summary: "Black Forest Labs' open-weight 12-billion-parameter rectified flow transformer for text-to-image generation, guidance-distilled from FLUX.1 [pro] and released under a non-commercial licence."
axis: architecture
source: "[[FLUX.1 dev model card]]"
locator: "Key Features and License sections"
# Release
developer: Black Forest Labs
released: "2024-08"
open-weights: yes
license: "FLUX.1 [dev] Non-Commercial License"
modalities: [text]
config: https://huggingface.co/black-forest-labs/FLUX.1-dev/raw/main/transformer/config.json
# Size
parameters: 1.2e10
active-parameters:
layers: 57
width: 3072
ffn-width: 12288
head-dimension: 128
attention-heads: 24
key-value-heads: 24
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: yes
# Feed-forward
activation: "[[GELU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data:
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**FLUX.1 [dev]** is Black Forest Labs' open-weight rectified flow transformer for text-to-image generation, announced on 1 August 2024 as a 12-billion-parameter model distilled from FLUX.1 [pro] and released under the FLUX.1 [dev] Non-Commercial License ([[FLUX.1 dev model card]], [[FLUX.1 announcement]]). Its architecture is a hybrid diffusion transformer of 19 multimodal double-stream blocks followed by 38 parallel single-stream blocks, of width 3072 and 24 attention heads of dimension 128, each head's queries and keys normalized by [[QK-norm|QK-norms]] and positions encoded by [[RoPE]] over three axes; every block feeds its [[GELU]] feed-forward branch of width 12288 and joins it to the stream by a gated [[Residual connection]], with [[Layer normalization (definition)|layer normalization]] before each sub-layer, modulated by shift and scale computed from the timestep and the pooled text condition ([`black-forest-labs/flux`](https://github.com/black-forest-labs/flux)).

```quote
FLUX.1 [dev] is a 12 billion parameter rectified flow transformer capable of generating images from text descriptions. [...] Trained using guidance distillation, making FLUX.1 [dev] more efficient. [...] Open weights to drive new scientific research, and empower artists to develop innovative workflows. [...] This model falls under the FLUX.1 [dev] Non-Commercial License .
```

## Remarks

- The model card and the announcement state no architecture beyond "rectified flow transformer" and 12 billion parameters. The numbers of the architecture are those of Black Forest Labs' reference implementation, `black-forest-labs/flux`, which the model card names and links: a width of 3072, an `mlp_ratio` of 4.0 giving a feed-forward width of 12288, 24 heads (so a head dimension of 128, the width over the heads), 19 double-stream and 38 single-stream blocks (57 in all), rotary positions on three axes of dimension 16, 56 and 56 with base 10000, and a distilled guidance embedding. The published `config.json` of the released weights is gated behind a licence acceptance and could not be read; `config` gives its address, and the numbers were read from the reference implementation and confirmed by the defaults of the `diffusers` conversion of the same weights.
- `parameters` is the card's 12 billion, which the announcement repeats as 12B; no source states an exact count, and the sizes of the released safetensors files (about 11.9 billion parameters in bfloat16) agree with it to the rounding.
- `released` is the month of the announcement, 1 August 2024; the Hugging Face repository record dates the creation of `black-forest-labs/FLUX.1-dev` to 31 July 2024, the day before.
- `open-weights` is yes and `license` is the FLUX.1 [dev] Non-Commercial License, which the card names; the card says generated outputs may be used for personal, scientific and commercial purposes as described in that licence.
- `modalities` is `[text]`: the card describes the model as generating images from text descriptions and tags it `text-to-image`, so text is the input the sources describe; the image output is not an input modality.
- `token-mixer` is [[Multi-head attention]]: every block's attention is multi-head self-attention over the image tokens, the text tokens in the double-stream blocks and the joint tokens in the single-stream blocks. The token mixers do not alternate between kinds, so `layer-pattern` is left empty.
- `positional-encoding` is [[RoPE]], which the announcement names as rotary positional embeddings and the implementation applies over three axes. `qk-norm` is yes: the reference implementation normalizes the queries and keys of every attention layer with a per-head RMSNorm of learned scale before their product.
- `activation` is [[GELU]]: the feed-forward branch of every block applies the tanh approximation of GELU. `normalization` is [[Layer normalization (definition)]] before each sub-layer, with the block norms having no learned affine parameters; the shift, scale and gate that modulate each block come from adaLN on the timestep and the pooled CLIP text condition, which is why `norm-placement` is `pre`. `connection` is [[Residual connection]]: each block adds its output to the stream through a learned gate.
- The card and the announcement state no training data, optimizer, schedule, batch size, precision or number of pretraining tokens, so those properties are left empty. The bfloat16 of the released weights is the format they are stored in, not a property of the training. The announcement says a more detailed tech report would be published, and none is cited here.
- `distilled-from` and `post-training` are left empty: the announcement says FLUX.1 [dev] is directly distilled from FLUX.1 [pro] and trained using guidance distillation, but neither FLUX.1 [pro] nor guidance distillation is a written or hub-planned entry of the catalogue, so neither property can name it.
- `vocabulary`, `context-length`, `tied-embeddings`, `reasoning-mode` and the mixture-of-experts properties are left empty: no source states them for this model. The model is dense, with no routed experts.
