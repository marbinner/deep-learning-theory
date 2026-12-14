---
type: definition
kind: object
family: trained-model
summary: "Meta's promptable segmentation model of 2023, the ViT-H variant of SAM, trained on the SA-1B masks and released on Hugging Face as facebook/sam-vit-huge."
axis: architecture
source: "[[kirillov2023segment]]"
locator: "Sections 1, 3 and 7, Appendix A; the model card and the configuration of the released weights (`config`) for the release and the architecture numbers"
# Release
developer: Meta
released: "2023-04"
open-weights: yes
license: apache-2.0
modalities: [image]
config: https://huggingface.co/facebook/sam-vit-huge/raw/main/config.json
# Size
parameters: 641090864
active-parameters:
layers: 32
width: 1280
ffn-width: 5120
head-dimension: 80
attention-heads: 16
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "28 windowed : 4 global"
positional-encoding: "[[Learned absolute position embeddings]]"
qk-norm:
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
optimizer: "[[AdamW]]"
schedule: "[[Step decay]]"
batch-size: "256 images"
precision:
multi-token-prediction:
data: "SA-1B, 1.1 billion segmentation masks on 11 million licensed images, collected by the three-stage data engine of the paper, with the masks of the final fully automatic stage only"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Segment Anything ViT-H** is Meta's promptable segmentation model of 2023, the ViT-H variant of the Segment Anything Model (SAM) of [[kirillov2023segment]], released with open weights under the Apache 2.0 licence on Hugging Face as `facebook/sam-vit-huge`: given an image and a prompt — a point, a box, a mask, or, in the paper, free-form text through the CLIP text encoder — it predicts the mask of the object the prompt denotes, and with an ambiguous prompt three masks that a head ranking them by predicted IoU orders. What is particular about it is that it is a foundation model for segmentation built by a data engine: the model itself generated, fully automatically, the 1.1 billion masks of its training set SA-1B, and it transfers zero-shot to image distributions and tasks it was not trained on, its single-point masks on a suite of 23 datasets often only slightly below the manually annotated ground truth. The image encoder is a ViT-H/16 initialized from an MAE pre-trained checkpoint: 32 blocks of width 1,280 over patches of 16 pixels of a 1,024 by 1,024 input, each with [[Multi-head attention]] of 16 heads of dimension 80 and a feed-forward block of width 5,120 under [[GELU]], [[Layer normalization (definition)|layer normalization]] before each sub-block on [[Residual connection|residual connections]], and learned absolute position embeddings over the 64 by 64 patch grid with decomposed relative position biases in the attention:

```quote
Motivated by scalability and access to strong pre-training, we use an MAE [47] pre-trained Vision Transformer (ViT) [33] with minimal adaptations to process high resolution inputs, specifically a ViT-H/16 with 14${\times}$14 windowed attention and four equally-spaced global attention blocks, following [62].
```

Every block attends within 14 by 14 windows of patches except the four equally spaced global blocks, which attend over the whole image. The encoder's output is a 16× downscaled embedding of the input image, reduced by two convolutions to 256 channels and read by a lightweight two-layer mask decoder — 8 heads, an MLP of internal dimension 2,048 — that combines it with the prompt embeddings and predicts the mask at a quarter of the input resolution. The model was trained on SA-1B, with its 1.1 billion masks on 11 million licensed images, for 90k iterations at a batch of 256 images with [[AdamW]] and a [[Step decay|step-wise decay of the learning rate]] after a linear warmup of 250 iterations, distributed over 256 GPUs. The released weights hold 641,090,864 parameters in all.

## Remarks

- The entry is the released checkpoint `facebook/sam-vit-huge`, the repository the hub names: the SAM paper's ViT-H model with the encoder and the decoder of its Appendix A. The `released` date is 2023-04, the month of the repository's creation date of 10 April 2023 and of the paper's first version of April 2023 (the arXiv record); the paper states no release date of its own, and its release statement says only that SAM is made available under a permissive open license (Apache 2.0) (Section 1). The repository was created by the Hugging Face team, as its model card states. The licence is the `apache-2.0` tag of the repository and the licence statement of the paper together.
- The size properties come from the published configuration file of the released weights, at the address in `config`: 32 layers (`num_hidden_layers`), a width of 1,280 (`hidden_size`), 16 attention heads (`num_attention_heads`), a patch size of 16 (`patch_size`) at an image size of 1,024 (`image_size`), `hidden_act` gelu, `window_size` 14 and `global_attn_indexes` [7, 15, 23, 31]; the head dimension is the width over the heads, 80. The feed-forward width is 5,120: the configuration's `vision_config.mlp_ratio` of 4.0 with the width 1,280 gives the internal dimension of the MLP block, which the configuration also records as `mlp_dim` 5120, and the block has one projection of 1,280 by 5,120 and one back, as the tensors of the released weights confirm. The paper states no width, no head count and no feed-forward width of its own; its name for the encoder is the ViT-H/16 of Appendix A. The configuration's `intermediate_size` of 6,144 is not the MLP width and no tensor of the released weights carries it: the neck of the encoder projects to the 256 channels of Appendix A (`output_channels` 256, the two neck convolutions of shape [256, 1280, 1, 1] and [256, 256, 3, 3]), and the key is one the released weights do not use.
- `parameters` counts the tensors of the released checkpoint, `model.safetensors` of the repository: 641,090,864 in all, of which the vision encoder holds 637,026,048, the mask decoder 4,058,340, the prompt encoder 6,220 and the shared image embedding 256. The paper states no parameter count, and the repository's page gives only the rounded 0.6B; the entry records the exact count of the released weights, as the [[Florence-2 Large]] and [[CLIP ViT-L-14]] entries do. The `active-parameters` property is left empty: no source states how many parameters act on a prompt, and every parameter acts on the image embedding computed once per image.
- `token-mixer` is [[Multi-head attention]]: the encoder is a stack of multi-head self-attention blocks and the mask decoder is a two-layer transformer, both standard multi-head attention. The windowed attention of 28 of the 32 blocks — the pattern the configuration records in `window_size` and `global_attn_indexes`, and the paper states for the image encoder — has no entry of the catalogue, written or planned, so `token-mixer` names the attention alone and `layer-pattern` records the pattern of the blocks: 28 blocks attend within 14 by 14 windows of patches and the four equally spaced blocks at indexes 7, 15, 23 and 31 attend over the whole 64 by 64 grid, as the paper's "four equally-spaced global attention blocks" states. The 2D windowed attention is not the [[Sliding-window attention]] entry, which is the windowing of one-dimensional sequences. The `qk-norm` property is left empty: the configuration has no key for it and the released attention code carries no normalization of the queries or the keys before their product.
- `positional-encoding` is [[Learned absolute position embeddings]]: the configuration sets `use_abs_pos` true, the released weights hold a learned `pos_embed` tensor of shape 1 × 64 × 64 × 1,280, one vector per patch position of the 1,024 by 1,024 input, and the released image-encoder code adds it to the patch embedding. The blocks carry a second, decomposed relative position bias in the attention as well (`use_rel_pos` true, the `rel_pos_h` and `rel_pos_w` tables of the released code), which no property of this family names; the body says so. The `key-value-heads` property is left empty: the attention gives every query head its own key and value, the ungrouped case that [[Multi-head attention]] covers, and no source states a separate count of key and value heads.
- `activation` is [[GELU]], from the configuration's `hidden_act` gelu and the released code, whose MLP block takes `act_layer` defaulting to `nn.GELU`. `normalization` is [[Layer normalization (definition)]] and `norm-placement` is pre, from the released code, which normalizes the input of each sub-block before the attention and before the feed-forward block, and from the paper, which follows each of its two neck convolutions with a layer normalization (Appendix A). `connection` is [[Residual connection]]: each block adds the output of its attention and of its feed-forward block to its input, the residual connections of the standard transformer blocks the paper calls them.
- `optimizer` is [[AdamW]] and `schedule` is [[Step decay]]: the paper trains with the AdamW optimizer, a linear learning-rate warmup of 250 iterations and a step-wise decay of the learning rate by a factor of 10 at 60k and 86666 iterations of the 90k (Appendix A). The [[Linear warmup]] part of the schedule has no property to name it beside the decay, so the body carries it. `batch-size` gives the batch of 256 images of the paper. `precision` is left empty: the paper names no number format of the training, and the F32 tensors of the released weights are the storage format rather than a statement about training. `training-tokens` is left empty: the model is not a language model, and the paper measures the training in images and epochs — 90k iterations at a batch of 256 images, about 2 epochs of SA-1B — not in tokens. `multi-token-prediction` is left empty: the property is written for language models, and the model predicts masks, not next tokens.
- `data` names SA-1B as the paper describes it: 11 million licensed and privacy-protecting images and 1.1 billion masks, of which the released model trains on the automatically generated masks of the final stage of the data engine only (Section 7). The paper breaks the images down by region and by income (Section 6, Table 1) but names no breakdown by data source — all images come from a single licensed photo provider — so `data` names the dataset without one.
- The model card of the repository states that the released checkpoint takes geometric prompts only, points, boxes and masks: the CLIP text encoder that the paper describes for free-form text prompts (Section 3, Appendix D.5) is not part of the released weights, and the body says so where it names the prompts. `post-training`, `reasoning-mode` and `distilled-from` are left empty: the paper describes no post-training of the released model beyond the training of Appendix A, no reasoning mode, and no distillation; the released checkpoint is the model of the paper itself. The configuration has no expert keys and no source describes routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- The paper gives no parameter count, and the repository's page gives only the rounded 0.6B; the exact count comes from counting the tensors of the released checkpoint, as above. The `parameters` of the entry counts the whole released checkpoint — encoder, neck, prompt encoder and mask decoder — not the image encoder alone, and the encoder alone holds 637,026,048 of them.