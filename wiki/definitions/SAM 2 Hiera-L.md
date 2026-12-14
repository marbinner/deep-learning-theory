---
type: definition
kind: object
family: trained-model
summary: "Meta's successor to Segment Anything, which segments in images and in videos, on Hugging Face as facebook/sam2-hiera-large."
axis: architecture
source: "[[ravi2024sam2]]"
locator: "Sections 4 and 7; Appendices D.1, D.2 and H.1; the model card of the released weights for the licence, the date the repository was created and the parameter count"
# Release
developer: Meta
released: "2024-08-02"
open-weights: yes
license: Apache 2.0
modalities: [image, video]
config: https://huggingface.co/facebook/sam2-hiera-large/raw/main/config.json
# Size
parameters: 224430642
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding:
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule:
batch-size: "256 images per batch in both stages"
precision: [bf16]
multi-token-prediction: no
data: "Pre-trained on static images of the SA-1B dataset, the image encoder initialized from MAE-pretrained Hiera; the released checkpoint trained further on the manually annotated masklets of SA-V (190.9K manual masklets over 50.9K videos) and on the Internal dataset (62.9K videos, 69.6K masklets), with SA-1B as the image part of the mixture (about 15.2% of it)"
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**SAM 2 Hiera-L** is the Hiera-L release of [[ravi2024sam2]]'s SAM 2, the successor of [[Segment Anything ViT-H]] to promptable segmentation in images and videos, released on Hugging Face as `facebook/sam2-hiera-large` under the Apache 2.0 licence: it takes point, box and mask prompts on frames of a video or of an image and predicts the masklet of the object of interest, a streaming transformer with a memory of past predictions and prompts ([[ravi2024sam2]], Sections 3 and 4). Its image encoder is a hierarchical [[Multi-head attention]] network, Hiera, initialized from MAE-pre-trained Hiera weights, with 48 blocks in four stages of 2, 6, 36 and 4, the widths of the stages growing 144, 288, 576 and 1,152 and the attention windowed except in blocks 23, 33 and 43, where it is global (the released configuration's `blocks_per_stage`, `embed_dim_per_stage` and `global_attention_blocks`; the paper, Section D.1, gives the global blocks 23, 33, 43 for L and the feature pyramid network that fuses the stride-16 and stride-32 features of the last two stages). The frame embeddings are conditioned by a memory attention of four stacked transformer blocks, each performing [[Multi-head attention|self-attention]] and cross-attention to the memory bank, then a feed-forward block, and carrying the [[RoPE|2d rotary position embedding]] over the spatial coordinates of the memories; the memory bank is a first-in-first-out queue of the memories of up to $N$ recent frames and of up to $M$ prompted frames, with the memories projected to 64 dimensions and object pointers of 256 dimensions split into four tokens of 64. A promptable mask decoder, following SAM's two-way blocks and adding a head that predicts whether the object is present on the frame, turns the conditioned embeddings into the mask ([[ravi2024sam2]], Section 4). The released weights hold 224,430,642 parameters in all, as the record of the model card on Hugging Face gives it, and the model runs at 30.2 frames per second on a single A100 GPU ([[ravi2024sam2]], Section 7). Pre-training runs on the images of SA-1B with [[AdamW]], at the bfloat16 precision and the batch of 256 images of both training stages ([[ravi2024sam2]], Sections D.2.1 and D.2.2), and the released checkpoint is trained further on the manually annotated masklets of SA-V and on Meta's internal video data, with SA-1B as the image part of the mixture (about 15.2% of it).

> [!notation]
> - $N$ — the number of recent frames whose memories the memory bank keeps in its first-in-first-out queue.
> - $M$ — the number of prompted frames whose memories the memory bank keeps; the source writes it `M`.

```quote
We introduce the Segment Anything Model 2 (SAM 2), a unified model for video and image segmentation (we consider an image as a single-frame video). [...] For real-time processing of arbitrarily long videos, we take a streaming approach, consuming video frames as they become available. [...] The image encoder is only run once for the entire interaction and its role is to provide unconditioned tokens (feature embeddings) representing each frame. We use an MAE (He et al., 2022) pre-trained Hiera (Ryali et al., 2023; Bolya et al., 2023) image encoder, which is hierarchical, allowing us to use multiscale features during decoding. [...] The role of memory attention is to condition the current frame features on the past frames features and predictions as well as on any new prompts. We stack $L$ transformer blocks, the first one taking the image encoding from the current frame as input. [...] The memory bank retains information about past predictions for the target object in the video by maintaining a FIFO queue of memories of up to $N$ recent frames and stores information from prompts in a FIFO queue of up to $M$ prompted frames.
```

## Remarks

- The entry is the released checkpoint `facebook/sam2-hiera-large`, the repository the hub names. Its model card gives no date, so `released` records the 2 August 2024 on which the Hugging Face repository was created, the day after the paper was submitted to arXiv on 1 August 2024. The licence is the Apache 2.0 that the model card and the repository state and that the paper's model card (Appendix H.1) names; `open-weights` is yes, the weights being downloadable as safetensors files. The paper's results are on a version of SAM 2 that the GitHub repository denotes "SAM 2.1", which the paper calls SAM 2 throughout (footnote 1, page 1).
- `parameters` is the exact total of the released safetensors, 224,430,642, as the record of the model card on Hugging Face gives it (224,430,642 in F32). The paper states no parameter count for SAM 2.
- The catalogue has one row of `layers`, `width`, `ffn-width`, `head-dimension`, `attention-heads`, `key-value-heads`, `vocabulary`, `context-length` and `tied-embeddings` per model, and SAM 2 is a composition of several stacks that no single number describes: the Hiera image encoder of 48 blocks in four stages, the memory attention of 4 blocks, the prompt encoder and the two-way mask decoder of 2 blocks. `layers` is left empty and the body and this remark carry the counts. `width` is left empty too: the backbone is hierarchical, the stage widths being 144, 288, 576 and 1,152 (the configuration's `embed_dim_per_stage`), and the memory attention, the prompt encoder and the mask decoder run at width 256; no one of these is the residual stream of the model. The stage widths, head counts and head dimensions are in the configuration's `blocks_per_stage`, `embed_dim_per_stage` and `num_attention_heads_per_stage` ([2, 4, 8, 16], so a head dimension of 72 in every stage), `window_size_per_stage` [8, 4, 16, 8] and `global_attention_blocks` [23, 33, 43]; the feed-forward blocks of the backbone have ratio 4 (`mlp_ratio`), and those of the memory attention a hidden size of 2,048 under the ReLU activation (`memory_attention_feed_forward_hidden_size`, `memory_attention_feed_forward_hidden_act`). The model has no token vocabulary and no text output, so `vocabulary` is left empty, and it is not a sequence model with a longest position, so `context-length` is left empty; `tied-embeddings` is left empty, the question arising only for a model with an embedding and an output layer over one vocabulary.
- `token-mixer` is [[Multi-head attention]]: the backbone's blocks are [[Multi-head attention]] over windows of the feature map, made global in blocks 23, 33 and 43, and the memory attention, the prompt encoder and the mask decoder hold vanilla [[Multi-head attention]], the paper saying "We use vanilla attention operations for self- and cross-attention" (Section 4). The alternation of windowed and global blocks has no property of the family to name it, and `layer-pattern` is left empty: the body gives the three global blocks. `head-dimension` is left empty with the other size properties, the head dimension of the backbone being 72 in every stage and that of the memory attention 256 (width 256 over its single head).
- `positional-encoding` is left empty: the model uses more than one scheme over its parts, which no single entry names. The Hiera backbone uses windowed absolute positional embeddings, following Bolya et al. (2023), interpolated to span across windows, and no relative positional encoding (Section D.1); the memory attention uses sinusoidal absolute positional embeddings and 2d rotary position embeddings over the spatial coordinates of the memories, the object pointer tokens excluded from the rotary part (Section D.1; the configuration records `memory_attention_rope_feat_sizes` [64, 64] and `memory_attention_rope_theta` 10,000). The wiki holds no entry for the windowed absolute embeddings of the backbone; [[RoPE]] is named in the body for the rotary part of the memory attention. `qk-norm` is left empty: no source states a normalization of the queries and the keys before their product.
- `activation` is [[GELU]]: the configuration sets `hidden_act` to `gelu` for the backbone, the mask decoder and the prompt encoder; the feed-forward block of the memory attention alone uses the ReLU, which the body and this remark name. The model is dense: no source gives any expert, routing or shared-expert count, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- `normalization` is [[Layer normalization (definition)]]: the backbone carries layer normalization with `layer_norm_eps` $10^{-6}$ in every block, as the configuration records. `norm-placement` is left empty: the configuration records no placement of the normalization relative to each block, and no source states one. `connection` is [[Residual connection]]: the blocks of the backbone, of the memory attention and of the mask decoder are residual blocks, as the standard transformer blocks the paper's description builds on are; the memory fusion module of the mask decoder carries a further learned scaling of its residual branch (`memory_fuser_layer_scale_init_value`), which no property names.
- `optimizer` is [[AdamW]], which both training stages use (Section D.2 and Table 12). `schedule` is left empty: the two stages use two schedules, the pre-training a reciprocal square-root schedule with a linear warm-up of 1,000 iterations and a linear cooldown of 5,000, the full training a cosine schedule with a linear warm-up of 7,500 iterations (Table 12), and the wiki holds no entry of the family `schedule` for the reciprocal square-root schedule, so no one entry names the two. `batch-size` gives the batch both stages sample, 256 images (Table 12), and `precision` takes bf16, which both stages train in (Table 12; the benchmarking of Appendix D.3 runs under automatic mixed precision with bfloat16). `training-tokens` is left empty: the model is not a language model, and the paper counts the training as steps, about 90k for the pre-training and about 150k for the full training, not as a token count.
- `multi-token-prediction` is no: the model predicts the mask of the frame from the prompts, one prediction per frame, under a focal, a dice and an IoU loss (Table 12), and no source states an objective that predicts more than the frame's mask.
- `data` names what Section D.2 discloses. The pre-training runs on static images of SA-1B with the image encoder initialized from MAE pre-trained Hiera (Section D.2.1); the released checkpoint is trained further on "SA-V manual + Internal and SA-1B" (Section D.2.2), the mixture of the full training being about 15.2% SA-1B, 70% SA-V and 14.8% Internal. SA-V is the 50.9K-video dataset the data engine collects, of which the manually annotated masklets number 190.9K (Section 5.2); the Internal dataset is 62.9K videos and 69.6K masklets of internally licensed video data (Section 5.2). The full training of the paper also includes a 10% subset of SA-1B and, in its default configuration, open-source video sets (DAVIS, MOSE, YouTubeVOS); the paper does not say which of these the released checkpoint's SA-1B is, so the entry names SA-1B without a share of its own.
- `post-training` is left empty: the paper describes the pre-training and the full training of Section D.2, including the fine-tuning on 16-frame sequences of Section D.2.2, and no reinforcement learning from human feedback, no reward model and no training on human preferences. `reasoning-mode` is none: neither the paper nor the card describes any mode in which the model reasons at length before it answers, and the model emits masks, not text. `distilled-from` is left empty: the paper says the image encoder is initialized from MAE pre-trained Hiera (Section D.2.1) and names no teacher whose outputs it matches, and the catalogue has no value for it.
- The wiki holds no entry of the catalogue, written or planned, for the Hiera backbone, for the feature pyramid network, for the memory attention or for the mask decoder, so no property names them and the body and these remarks describe them. The paper's default setup for its zero-shot experiments is the Hiera-B+ encoder (Section 6); the Hiera-L entry above is the released checkpoint `facebook/sam2-hiera-large`, which the paper's Section 7 reports at 30.2 frames per second on a single A100 GPU.
- The source writes the two queue lengths of the memory bank as `N` and `M`; the body keeps both letters and this note declares them. The configuration's `memory_attention_num_layers` is 4, which Section D.1 states as the default.
