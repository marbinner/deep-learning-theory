---
type: definition
kind: object
family: trained-model
summary: "Meta's giant DINOv2 of 2023, a 1.1-billion-parameter vision transformer trained from scratch by self-supervision on 142 million curated images, released under Apache 2.0 as facebook/dinov2-giant."
axis: architecture
source: "[[oquab2023dinov2]]"
locator: "Section 4, Section 5, Appendix B.1, Tables 16 and 17"
# Release
developer: Meta
released: "2023-07"
open-weights: yes
license: apache-2.0
modalities: [image]
config: https://huggingface.co/facebook/dinov2-giant/raw/main/config.json
# Size
parameters: 1136480768
active-parameters:
layers: 40
width: 1536
ffn-width: 4096
head-dimension: 64
attention-heads: 24
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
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
optimizer: "[[AdamW]]"
schedule: "[[Linear warmup]]"
batch-size: "3072 images"
precision: [fp16, fp32]
multi-token-prediction:
data: "LVD-142M, a curated collection of 142 million images assembled by retrieval from a pool of 1.2 billion unique crawled images towards several curated datasets, including ImageNet-22k and the train split of ImageNet-1k"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**DINOv2 ViT-g** is Meta's giant DINOv2, a 1.1-billion-parameter vision transformer trained from scratch by self-supervision and released with open weights on Hugging Face as `facebook/dinov2-giant`: the largest of the DINOv2 family, on which the smaller models of the family are distilled. It is a Transformer encoder over patches of 14 pixels of the input image, with a learned class token and [[Learned absolute position embeddings|learned absolute position embeddings]], 40 blocks of width 1,536 and 24 attention heads of dimension 64, and feed-forward blocks of width 4,096 under the [[SwiGLU]] gate; each block normalizes its input once with [[Layer normalization (definition)]] before its attention and before its feed-forward block, and adds both outputs to it with [[Residual connection|residual connections]]. It was pretrained with a discriminative self-supervised objective that combines the DINO image-level loss and the iBOT patch-level masked-imaging loss with SwAV's centering and a KoLeo regularizer, on LVD-142M, a curated collection of 142 million images, for 625k iterations at a batch size of 3,072 images with [[AdamW]], a learning-rate warmup of 100k iterations, in float16 with float32 optimizer state. Its frozen features set the state of the art among self-supervised encoders on image-level benchmarks; on the pixel-level benchmarks the paper's own words are that they almost match the state of the art on Pascal VOC and come close to it on ADE20k, and the paper distils smaller models from it.

```quote
We learn our features with a discriminative self-supervised method that can be seen as a combination of DINO and iBOT losses with the centering of SwAV (Caron et al., 2020). [...] In terms of models, we train a ViT model (Dosovitskiy et al., 2021) with 1B parameters and distill it into a series of smaller models that surpass the best available general-purpose features, OpenCLIP (Ilharco et al., 2021) on most of the benchmarks at image and pixel levels.
```

## Remarks

- The entry is the released checkpoint `facebook/dinov2-giant`, trained from scratch on LVD-142M; the paper's Table 17 names it ViT-g/14 (from scratch). The paper's Section 5 gives the embedding dimension as 1536 with 24 heads of 64 dimensions, chosen for compute efficiency, and counts the backbone at 1.1B parameters; the safetensors of the released checkpoint count 1,136,480,768 parameters, which the entry records. The `released` date is the creation date of the Hugging Face repository, 17 July 2023, in its record at `https://huggingface.co/api/models/facebook/dinov2-giant`; the paper was first posted on arXiv in April 2023. The licence is the `apache-2.0` tag of the repository and the licence statement of Section 5.
- The size properties come from the published configuration file of the released weights, at the address in `config`: 40 layers (`num_hidden_layers`), a width of 1,536 (`hidden_size`), 24 attention heads (`num_attention_heads`), a feed-forward ratio of 4 (`mlp_ratio`), a patch size of 14 (`patch_size`) at an image size of 518 (`image_size`), and `use_swiglu_ffn` true. The paper's Table 17 gives the same width, heads and blocks for the from-scratch ViT-g, and Section 5 gives the 64-dimension heads. The feed-forward width is 4,096, not the 6,144 that `mlp_ratio` alone gives: the configuration's `use_swiglu_ffn` makes the block the gated unit of [[SwiGLU]], whose gated implementation reduces the feed-forward width to two thirds of $4d$, rounded up to a multiple of 8 — $6,144 \to 4,096$ at a width of 1,536 — so that its parameter count matches the plain feed-forward layer it replaces, as the [[SwiGLU]] entry states, and the released code does: `SwiGLUFFNFused` in `dinov2/layers/swiglu_ffn.py` computes `(int(hidden_features * 2 / 3) + 7) // 8 * 8`, which the released training configuration selects with `ffn_layer: swiglufused`. The tensors of the released checkpoint confirm it, `mlp.weights_in` of shape 8,192 × 1,536 being the gate and the value projection of 4,096 each and `mlp.weights_out` of shape 1,536 × 4,096. The paper itself states no feed-forward width, only that the from-scratch models use SwiGLU (Table 17). The `hidden_act` of `gelu` in the configuration is not used while `use_swiglu_ffn` is set. The head dimension is 64, the width over the heads, as the paper states.
- The training properties come from Appendix B.1 of the paper: Table 16 gives the drop rate of the from-scratch model as 0.4 and, in its caption, 625k iterations, [[AdamW]], a learning-rate warmup of 100k iterations, a weight decay cosine schedule from 0.04 to 0.2, a teacher momentum cosine schedule from 0.994 to 1, float16 precision in all cases except that the DINO heads reduce their gradients in float32, and a batch size of 3,072 for DINOv2-g. The FSDP paragraph of Section 5 states that the weight shards are stored in float32 precision as required by the optimizer, so `precision` lists [fp16, fp32]. `schedule` links [[Linear warmup]] for the warmup, the phase the paper names for the learning rate; the cosine schedules of Table 16 are those of the weight decay and of the teacher momentum, not of the learning rate, and no single entry of the catalogue names the warmup followed by a decay of the rate.
- The activation is [[SwiGLU]]: Table 17 of the paper names SwiGLU for the models trained from scratch, and the configuration's `use_swiglu_ffn` records it for the released weights. The paper states the class token where it describes the DINO loss, "Both features are coming from the class token of a ViT", without saying it is learned; the released code makes it so, `self.cls_token = nn.Parameter(...)` in `dinov2/models/vision_transformer.py`. The patch size is the paper's in the model's name ViT-g/14, in the ablation row "+Patch size 14" (Table 1) and in `patch_size: 14` of the training configuration `dinov2/configs/train/vitg14.yaml`, which the released configuration also carries. The normalization of the blocks is read from the released code, `norm_layer = partial(nn.LayerNorm, eps=1e-6)` in `dinov2/models/vision_transformer.py`, and the residual connections from `dinov2/layers/block.py`, `x = x + attn_residual_func(x)` and `x = x + ffn_residual_func(x)`: the paper states no block structure of its own beyond the name. The positional encoding is [[Learned absolute position embeddings]]: the released checkpoint carries an `embeddings.position_embeddings` tensor of shape 1 × 1,370 × 1,536, one vector per patch position and the class token, and the model card of the repository says that absolute position embeddings are added; the paper itself names no positional encoding for the ViT-g. The `qk-norm` property is left empty: the configuration has no key for it, the released attention carries no normalization of the queries or the keys, and no source states one. Every layer has the same token mixer, so `layer-pattern` is empty. The `key-value-heads` property is left empty: the paper states no separate count of key and value heads, and the attention of the released weights gives every query head its own key and value, the ungrouped case that [[Multi-head attention]] covers. `vocabulary` and `context-length` are left empty: the model is an image encoder, and neither the paper nor the configuration states a token vocabulary or a context length for it. `tied-embeddings` is left empty: the model produces no text, so there is no output embedding to tie.
- The `training-tokens` property is left empty: the paper gives the number of iterations (625k) and the batch size (3,072) but no number of tokens or of images seen in total. `multi-token-prediction` is left empty: the paper does not say whether the objective predicts more than one patch, and the catalogue's property is written for language models. `post-training`, `reasoning-mode` and `distilled-from` are left empty: the released checkpoint is the pretrained backbone itself, the paper states no post-training of it, and it is the model from which the smaller DINOv2 models are distilled, not a model distilled from another. The paper's Table 16 gives the drop rate as 0.4 and an initial LayerScale value of 1e-5, but the catalogue has no property for stochastic depth or for LayerScale, so neither is recorded; the [[Stochastic depth]] entry is a training procedure of the `regularizer` family, not a property of a model.