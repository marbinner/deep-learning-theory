---
type: definition
kind: object
family: trained-model
summary: "LAION's open reproduction of CLIP at its largest size, trained on LAION-2B, on Hugging Face as laion/CLIP-ViT-bigG-14-laion2B-39B-b160k."
axis: architecture
source: "[[cherti2022reproducible]]"
locator: "Sections 3.1, 3.2, 4.1 and Appendix Tables 18 and 25 for the training recipe and the architecture; the model card and the configuration of the released weights (`config`, `open_clip_config`) for the release, the licence and the architecture numbers"
# Release
developer: LAION
released: "2023-01-23"
open-weights: true
license: MIT
modalities: [text, image]
config: https://huggingface.co/laion/CLIP-ViT-bigG-14-laion2B-39B-b160k/raw/main/config.json
# Size
parameters: 2539567105
active-parameters:
layers: 48
width: 1664
ffn-width: 8192
head-dimension: 104
attention-heads: 16
key-value-heads:
vocabulary: 49408
context-length: 77
tied-embeddings: true
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size:
precision:
multi-token-prediction:
data: "LAION-2B, the 2.32-billion-sample English subset of LAION-5B, an open dataset of image-text pairs collected from Common Crawl and filtered by CLIP similarity; the model card says fine-tuning was also partially done on LAION-A, a 900-million-sample subset of LAION-2B filtered with aesthetic V2 4.5+ and phash-deduplicated."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**OpenCLIP ViT-bigG-14** is LAION's contrastive image-text model of 2023, the largest size of the CLIP family that LAION retrained in the open on the LAION-2B dataset: an image encoder and a text encoder trained to predict which caption goes with which image among the pairings of a batch, by the InfoNCE loss, following the recipe of the original CLIP with larger batch sizes ([[cherti2022reproducible]], Section 3.2). The released weights on Hugging Face as `laion/CLIP-ViT-bigG-14-laion2B-39B-b160k` pair a 48-layer vision transformer of width 1,664 that reads a 224 by 224 pixel image as 14-pixel patches, with [[Multi-head attention]] over 16 heads of width 104 and [[GELU]] feed-forward blocks of width 8,192, and a 32-layer text transformer of width 1,280 with 20 heads, a vocabulary of 49,408 byte-pair tokens and a context of 77 tokens; both towers carry [[Layer normalization (definition)|layer normalization]], and as the OpenCLIP implementation builds both towers, blocks joined by [[Residual connection|residual connections]], and [[Learned absolute position embeddings]], and each projection maps its representation into a shared 1,280-dimensional embedding space where the learned logit scale scales the similarity of the two embeddings. The released weights hold 2,539,567,105 parameters in all, 1,847,037,184 in the image tower with its projection, 693,021,440 in the text tower, 1,638,400 in the text projection and the learned logit scale as one parameter; the paper's Table 25 gives this architecture, which it names ViT-G/14, 2.54 billion parameters and 532.92 GMAC. The paper predicts that a ViT-G/14 CLIP model trained on 68B image-text samples from scratch reaches 81.9% zero-shot top-1 accuracy on ImageNet (Abstract, Section 4.1), and the model card of the repository reports 80.1 zero-shot top-1 on ImageNet-1k for the released weights, without saying how it was measured. The training runs the paper measures stop at ViT-g/14; the card says the ViT-bigG/14 was trained with the LAION-2B English subset of LAION-5B using OpenCLIP, the training done by Mitchell Wortsman on the stability.ai cluster, and the card states the model's licence is MIT.

```quote
Predictions for model performance on larger scales made on the basis of the scaling laws estimate 81.9% zero-shot top-1 accuracy on ImageNet for a ViT-G/14 CLIP model trained on 68B image-text samples from scratch.
```

## Remarks

- The entry describes the weights that the repository `laion/CLIP-ViT-bigG-14-laion2B-39B-b160k` releases. The paper's own training runs span ViT-B/32, ViT-B/16, ViT-L/14, ViT-H/14 and ViT-g/14, with restricted measurements at the two largest scales (34B samples seen for H/14, 13B for g/14; Section 3.2), so the ViT-G/14 of Table 25 is an architecture the paper considers and extrapolates to, not one of its trained runs; the model the card releases at this size is trained by LAION with OpenCLIP, and the card says its training procedure "will soon be discussed by a blog post on laion.ai". The `released` property is the day the repository was created on Hugging Face (2023-01-23), which the API records; the weight files were uploaded on 2023-01-23 and 2023-01-24, and no source names a release day.
- The architecture numbers are those of the configuration files of the released weights: `vision_config` gives `hidden_size` 1,664 (the width), `intermediate_size` 8,192 (the feed-forward width), `num_hidden_layers` 48 (the blocks), `num_attention_heads` 16, `patch_size` 14, `image_size` 224, `hidden_act` `gelu` and `layer_norm_eps` $10^{-5}$; `text_config` gives `hidden_size` 1,280, `intermediate_size` 5,120, `num_hidden_layers` 32, `num_attention_heads` 20, `vocab_size` 49,408, `max_position_embeddings` 77, `tie_word_embeddings` true and the same activation and `layer_norm_eps`; the top level gives `projection_dim` 1,280 and `logit_scale_init_value` 2.6592. The `open_clip_config.json` of the repository gives the same numbers in OpenCLIP's own names — `width` 1,664, `layers` 48, `head_width` 104, `mlp_ratio` 4.9231 and `patch_size` 14 for the vision tower, `width` 1,280, `heads` 20, `layers` 32, `vocab_size` 49,408 and `context_length` 77 for the text tower — and the paper's Table 25 gives the ViT-G/14 the width pair 1,664 / 1,280, the embedding 1,280 and the depth pair 48 / 32. Where the sources say different things the entry follows the configuration, which describes the released weights; here they agree.
- The entry takes the vision tower for `layers`, `width`, `ffn-width`, `attention-heads` and `head-dimension`, the tower that gives the model its name; the text tower's 32 layers of width 1,280 and 20 heads are named in the body, and the single number of each property cannot hold both towers. `head-dimension` is 104: the `open_clip_config.json` gives it as `head_width` 104, and the width 1,664 over 16 heads gives 104 as well. `key-value-heads` is left empty because the released weights give the query, key and value projections the same width, so every head is a key and value head, and no source states the property. `qk-norm` is left empty: neither configuration records a query-key normalization, and the paper does not state one.
- The parameter count 2,539,567,105 is the sum over the shapes in the safetensors header of the released checkpoint: 1,844,907,264 in the image tower (the patch convolution, the class and position embeddings, the 48 blocks and the two final layer normalizations), 2,129,920 in the vision projection of shape 1,664 by 1,280, 693,021,440 in the text tower (the token and position embeddings, the 32 blocks and the final layer normalization), 1,638,400 in the text projection, and one parameter, the learned logit scale; the five sums add to the exact total. The paper's Table 25 rounds the total to 2.54 billion, and the entry gives the exact total. `tied-embeddings` is true: the configuration says so and the released weights hold one token-embedding tensor of shape 49,408 by 1,280 used as both the input and the output embedding of the text tower.
- The `token-mixer` links [[Multi-head attention]]: the released weights give both towers self-attention with a fused query-key-value projection and an output projection — the checkpoint holds `attn.in_proj_weight` of shape 3d by d and `attn.out_proj` per block — and the OpenCLIP implementation builds each attention as PyTorch's `nn.MultiheadAttention`, scaled dot-product attention over parallel heads; the paper does not name the attention beyond that. The text tower's attention is causal: the implementation builds a causal mask for it.
- The `positional-encoding` links [[Learned absolute position embeddings]]: the released weights hold a `positional_embedding` of shape 77 by 1,280 for the text tower and a learned positional embedding of shape 257 by 1,664 for the image tower's 256 patches plus the class token, and the implementation adds it to the token embedding before the first layer in both towers.
- The `activation` links [[GELU]]: both configurations name `hidden_act` `gelu`, the Gaussian error linear unit that the entry defines, and the OpenCLIP implementation builds the feed-forward blocks with `nn.GELU`; unlike the quick-GELU of the released OpenAI CLIP weights, this is the exact function, so the property links the entry that defines it. The `normalization` links [[Layer normalization (definition)]]: both towers carry layer normalization, the released weights hold layer-norm weights in every block of both towers plus the final norms, with `layer_norm_eps` $10^{-5}$. `norm-placement` is left empty: the implementation places the normalization before each sublayer (pre-norm), but neither configuration records a placement and the paper does not say where the normalization stands relative to each block. The `connection` links [[Residual connection]]: the released weights hold no separate residual tensors, and the implementation adds each block's output to its input.
- The `optimizer` links [[AdamW]]: the paper says the training uses "Adam with decoupled weight regularization [47] (i.e., AdamW)" with $\beta_{1}=0.9$, $\beta_{2}=0.98$ and weight decay 0.2 (Section 3.2), naming the optimizer word for word. `schedule` links [[Cosine decay]]: the paper says each number of samples seen gets a separate training experiment "with a cosine annealing learning schedule adapted to the number of samples" (Section 3.2), which is the rule that entry defines. The two properties describe the recipe of the paper's runs, which the card says the released model follows; the card itself records no optimizer or schedule.
- The `precision` is left empty: the paper says the models are trained "using mixed precision" and that the larger scales of its own runs (ViT-L/14, H/14, g/14) switched from float16 to bfloat16 after loss spikes (Section 3.2), but the ViT-G/14 is not among the runs the paper names, and no source states the number formats the released model was trained with; the configuration's `torch_dtype` is `float32`, the precision of the released weights rather than of training. `batch-size` and `training-tokens` are left empty: the paper's global batch sizes of 86-88K samples (Section 3.2) are those of its own runs, and the repository name's `39B` and `b160k` are not stated as values by any source the entry can cite — the card gives no batch size and no sample count.
- `data` gives LAION-2B as the paper and the card name it: the paper defines LAION-2B as the 2.32-billion-sample English subset of LAION-5B (Section 3.1), and the card says the model was trained with "the 2 Billion sample English subset of LAION-5B" and that "fine-tuning was also partially done on LAION-A, a 900M subset of LAION-2B filtered with aesthetic V2 4.5+ and phash deduplicated". The card's fine-tuning sentence describes a partially done fine-tune, not a post-training method of the released weights, so `post-training` is left empty; `reasoning-mode` and `distilled-from` are left empty for the same reason, and the model is trained to predict which caption pairs with which image, not to predict the next token, so `multi-token-prediction` is left empty.
- The model is dense: it has no mixture-of-experts layer, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty. The `license` is MIT: the card says "The license for this model is MIT." and the repository's front matter carries `license: mit`. The card reports the model "achieves a 80.1 zero-shot top-1 accuracy on ImageNet-1k" without saying how it was measured, and the paper predicts 81.9% for a ViT-G/14 trained on 68B samples seen — a prediction, not a measurement; the two numbers describe different training runs and are both given here as their sources state them. The learned temperature of the shared embedding space is the single parameter `logit_scale` of the released weights, initialized at the configuration's `logit_scale_init_value` 2.6592.