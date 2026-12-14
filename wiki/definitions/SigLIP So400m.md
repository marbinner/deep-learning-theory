---
type: definition
kind: object
family: trained-model
summary: "Google's image-text model trained with a sigmoid loss on pairs in place of the softmax contrastive loss, on Hugging Face as google/siglip-so400m-patch14-384."
axis: architecture
source: "[[zhai2023sigmoid]]"
locator: "Sections 3.2, 4, 4.2, 4.6, 4.7 and Appendix F, Table 3; the model card, the configuration and the safetensors of the released weights (`config`)"
# Release
developer: Google
released: "2024-01"
open-weights: yes
license: apache-2.0
modalities: [image, text]
config: https://huggingface.co/google/siglip-so400m-patch14-384/raw/main/config.json
# Size
parameters: 877960498
active-parameters:
layers: 27
width: 1152
ffn-width: 4304
head-dimension: 72
attention-heads: 16
key-value-heads:
vocabulary: 32000
context-length: 64
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "Multi-head attention in all 27 layers"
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
optimizer:
schedule: "[[Cosine decay]]"
batch-size: "32k examples"
precision:
multi-token-prediction:
data: "WebLI, a subset filtered to contain mostly English"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**SigLIP So400m** is Google's image-text model trained with the sigmoid loss in place of the softmax contrastive loss: an image encoder and a text encoder, of the same size, score every image-text pair on its own as a binary classification, with no global view of the batch for normalization ([[zhai2023sigmoid]], Section 3.2), and the released weights on Hugging Face as `google/siglip-so400m-patch14-384` carry the largest size of the family, the shape-optimized SoViT-400M, which the paper's model card names as one of the three sizes of the pair. What is particular about it is the pair's shape and the loss: the released weights hold two stacks of 27 blocks of width 1152 with 16 [[Multi-head attention|heads of dimension 72]] and [[GELU]] feed-forward blocks of width 4304, the vision side reading a $384\times 384$ pixel image as $27\times 27=729$ patches of 14 pixels with a learned position embedding, and the text side reading a sentencepiece vocabulary of 32,000 tokens cropped to the first 64, both sides carrying [[Layer normalization (definition)|layer normalization]] before every sub-layer on top of [[Residual connection|residual connections]] and mapping to a shared 1152-dimensional space where the [[Sigmoid contrastive loss|sigmoid loss]]'s learned temperature and bias scale and shift the similarity; the released weights hold 877,960,498 parameters in all. The paper trains this size on a WebLI subset filtered to contain mostly English, for 40 billion examples seen at a batch size of 32k, then 5 billion more at the target resolution with a learning rate 100 times smaller and no weight decay, the default optimizer being ScalingViT-Adafactor and the default schedule a [[Cosine decay|cosine schedule]]; its model card says the models are developed in the big_vision codebase and trained on Google Cloud TPUs, and its Table 3 reports the variant at 729 patches an ImageNet zero-shot accuracy of 83.2, above all the larger models the table compares it with.

```quote
We present results in Table 3 using ViT-B, ViT-L or So-400m [1] as the vision encoder, with a text encoder of the same size (B, L and So-400m respectively). [...] Following the recipe described in Section 4.2, we train both models for 40 billion examples seen at batch size 32 k [...] To get SigLIP models for different resolutions, we train for 5 billion more examples at the target resolution, with a 100x smaller learning rate and no weight decay. [...] The vision and language encoders always have the same size, one of ViT-B, ViT-L and SoViT-400M [1]. [...] The text encoder takes a tokenized text [38, 54] cropped to the first 64 tokens as input.
```

## Remarks

- The entry describes the weights that the repository `google/siglip-so400m-patch14-384` releases, the shape-optimized variant of the SigLIP paper: the paper's Section 4.6 scales SigLIP with "ViT-B, ViT-L or So-400m [...] as the vision encoder, with a text encoder of the same size", and its model card (Appendix F) names the three sizes as "one of ViT-B, ViT-L and SoViT-400M" with the feature dimension 1152 for the last. The repository's model card says the model has the SoViT-400m architecture of [[alabdulmohsin2023getting]], the shape paper itself, which gives the shape its name: "The resulting model, SoViT-400m/14, is significantly smaller and faster, yet equally competitive. It has a width of 1152, depth 27, and MLP dim 4304." The shape paper pretrains its own model on JFT-3B; the SigLIP weights of this entry are pretrained on WebLI, as the SigLIP paper says, and take from the shape paper only the shape.
- The numbers of the architecture are those of the configuration file of the released weights, whose `vision_config` and `text_config` agree on `hidden_size` 1152 (the width), `intermediate_size` 4304 (the feed-forward width), `num_hidden_layers` 27 and `num_attention_heads` 16, and the vision side adds `image_size` 384 and `patch_size` 14. They agree with the paper's model card, which gives the feature dimension of SoViT-400M as 1152 and crops the text to the first 64 tokens, and with the shape paper's width 1152, depth 27 and MLP dim 4304. The `config` names no `vocab_size` and no head dimension: the 32,000 of the vocabulary is the number of rows of the `token_embedding` of the released weights, which the paper's Section 4.2 says is a 32k sentencepiece tokenizer trained on the English C4, and the 72 of `head-dimension` is the width over the 16 heads, as the [[CLIP ViT-L-14]] entry records the head dimension of its own model; `key-value-heads` is left empty, as there the entry does, because the query, key and value projections have the same width and every head is a key and value head.
- The `token-mixer` links [[Multi-head attention]] and the `positional-encoding` links [[Learned absolute position embeddings]]: the released weights hold a `position_embedding` on both sides, 729 by 1152 for the image patches and 64 by 1152 for the text tokens, and the `big_vision` codebase that the paper's model card names builds the So400m variant with learned position embeddings (`posemb: "learn"`) and multi-head attention blocks. The `normalization` links [[Layer normalization (definition)]] and `norm-placement` is `pre`: the codebase's encoder block normalizes before the attention and before the feed-forward block and adds each sub-layer's output to the residual stream, which is pre-normalization, and the released weights hold two `layer_norm` weights per block beside the post-norm and the final norm of each tower. The `connection` links [[Residual connection]]: the weights hold no separate residual tensors and the codebase adds each block's output to its input. The `activation` links [[GELU]]: the codebase's feed-forward block uses `nn.gelu`, the exact Gaussian error linear unit of the [[GELU]] entry, and the paper does not name the activation.
- The `parameters` 877,960,498 is the sum over the shapes in the safetensors header of the released checkpoint: 428,225,600 in the image tower (the patch embedding, the 27 blocks, the head of the vision tower and the post-norm), 449,734,896 in the text tower (the token and position embeddings, the 27 blocks, the final layer norm and the output head) and the two parameters `logit_bias` and `logit_scale`, the learnable bias and temperature of the [[Sigmoid contrastive loss]]. The paper gives no count of parameters, and the model page rounds the total to 0.9B; the entry gives the exact total. The `tied-embeddings` is `no`: the released weights hold a `text_model.head.weight` of 1152 by 1152 beside the 32,000 by 1152 `token_embedding`, so the output layer of the text tower does not share the weights of its input embedding.
- The `optimizer` is left empty: the paper says it uses "the ScalingViT-Adafactor optimizer [...] by default for all our experiments" (Section 4), the variant of [[Adafactor]] that the ScalingViT paper of Zhai, Kolesnikov, Houlsby and Beyer defines, with $\beta_1 = 0.9$ and $\beta_2 = 0.95$ (Appendix A) and, in Section 4.7, the second moment reduced from the default 0.999 to 0.95 to stabilize large-batch training; the wiki's [[Adafactor]] entry defines the plain Adafactor of Shazeer et al. and the paper's own words name the variant, so the entry does not link the property to that note, as the [[CLIP ViT-L-14]] entry does for its own optimizer. The body names the recipe.
- The `schedule` links [[Cosine decay]]: the paper's Appendix A says the learning rate "is decayed to zero with a cosine learning rate schedule", the rule the [[Cosine decay]] entry defines, after a linear warm-up over the first 200 million examples seen; the `batch-size` is the 32k of Section 4.6, whose unit the paper gives as examples seen, not tokens, so `training-tokens` is left empty. The `precision` is left empty: the configuration's `torch_dtype` is `float32`, the storage format of the released weights and not a number format of training, as the [[CLIP ViT-L-14]] and [[DBRX]] entries leave it. The `data` gives the WebLI subset of the paper's model card: the paper's Section 4.2 says the SigLIP models are pretrained on WebLI "using only English image and text pairs", and its model card says the subset is "filtered to contain mostly English".
- The `released` is the month of the Hugging Face repository, 2024-01: the repository was created on 8 January 2024 and the first capture of its page is of 28 January 2024. The paper first appeared on arXiv on 27 March 2023, and its comment says the models are released at `https://github.com/google-research/big_vision`; the paper itself names no date for the So400m weights, and the base and large variants of the family came to the same organisation before this one. The `open-weights` is yes and the `license` is the apache-2.0 that the repository's metadata and its card name for the weights.
- The model is dense, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty. `qk-norm` is left empty: no source states a normalization of the queries and the keys before their product. The `post-training`, `reasoning-mode` and `distilled-from` are left empty: the paper says the models are pretrained from scratch on WebLI and describes no post-training, no reasoning mode and no distillation source. The `multi-token-prediction` is left empty: the model is trained to predict which image pairs with which text, not to predict the next token.
- The vision tower and the text tower each have 27 layers and no source states a separate count of layers for one tower alone; the entry gives 27 for both, as the paper's model card says the two encoders always have the same size. The 729 patches of the vision tower at $384\times 384$ pixels are the paper's Table 3, which reports the variant at 729 patches; the paper's Section 4.6 says the resolution variants are trained by seeing 5 billion more examples at the target resolution, and the repository also releases the 224-pixel variant of the same weights.
- The paper states no number of training tokens for this size, only the examples seen, so `training-tokens` is left empty. The model card's statement that the models are "developed in the big vision codebase and trained on Google Cloud TPUs" is the source of the codebase facts the remarks above name; the codebase's own `big_vision` repository carries no paper of its own, and the facts are read from its source as the repository of the released weights names it.