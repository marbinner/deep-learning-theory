---
type: definition
kind: object
family: trained-model
summary: "The latent text-to-image diffusion model of 2022, fine-tuned from v1-2 for 595k steps at 512x512 on laion-aesthetics v2 5+; the released repository is a mirror of the now deprecated runwayml/stable-diffusion-v1-5."
axis: architecture
source: "[[SD 1.5 model card]]"
locator: "the model card for the release, the licence, the fine-tune, the training procedure and the training totals; [[rombach2022high]], Sections 3 and 4.3.1, for the model class; the configuration files of the released repository (`config`) for the architecture numbers"
# Release
developer: "CompVis (Robin Rombach, Patrick Esser), with Stability AI and Runway"
released:
open-weights: yes
license: "CreativeML OpenRAIL-M"
modalities: [text]
config: https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-v1-5/raw/main/unet/config.json
# Size
parameters: 8.6e8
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
activation: "[[SiLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Group normalization]]"
norm-placement:
connection: "[[U-Net skip connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule:
batch-size: "2048"
precision:
multi-token-prediction:
data: "LAION-2B (en) and subsets thereof; the v1-5 checkpoint was fine-tuned on \"laion-aesthetics v2 5+\" for 595k steps at resolution 512x512, with 10% dropping of the text-conditioning to improve classifier-free guidance sampling. The card names no further filter for that subset."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Stable Diffusion 1.5** is the released checkpoint `stable-diffusion-v1-5/stable-diffusion-v1-5` of the Stable Diffusion family: a latent text-to-image diffusion model of the kind [[rombach2022high]] introduces, in which a diffusion model runs in the latent space of a pretrained autoencoder instead of in pixel space. The checkpoint was initialized with the weights of the Stable Diffusion v1-2 checkpoint and fine-tuned on 595k steps at resolution 512x512 on "laion-aesthetics v2 5+", a subset of laion2B-en, with 10% dropping of the text-conditioning to improve classifier-free guidance sampling ([[SD 1.5 model card]], Model Card). Its diffusion backbone is the [[U-Net]] of the Stable Diffusion v1 configuration: a time-conditional convolutional U-Net over the $4$-channel latent of an autoencoder that downsamples an image by a factor of $8$, conditioned on text through [[Multi-head attention|cross-attention]] on the non-pooled output of a frozen [[CLIP ViT-L-14]] text encoder, as the Imagen paper suggests ([[SD 1.5 model card]], Training). Its U-Net holds 859,520,964 parameters, which the Stable Diffusion repository rounds to 860M, and the three parts of the checkpoint — the U-Net, the autoencoder and the frozen text encoder — hold 1,066,235,384 parameters, with 12,002 more in the scheduler buffers of the same safetensors file, 1,066,247,386 in all, counted from that file; the repository names no total. The U-Net works at four resolutions with channel widths 320, 640, 1280 and 1280, two residual blocks per level, [[SiLU]] activations and [[Group normalization]] with 32 groups, and places its attention at the three highest-resolution levels (downsampling factors 1, 2 and 4), where each block is one [[Multi-head attention|multi-head self-attention]] over the flattened spatial positions, then one [[Multi-head attention|multi-head cross-attention]] to the 768-dimensional text embeddings, then a [[GeGLU]] feed-forward block, with 8 heads whose dimension is 40, 80 and 160 at the three levels (the channel width divided by 8); the blocks are joined to the stream by [[Residual connection|residual connections]] and the contracting path feeds the expanding path through [[U-Net skip connection|U-Net skip connections]], which concatenate the downsampled feature map the contracting path left at that resolution with the feature map of the expanding path at the same resolution. The released repository is a mirror of the now deprecated `runwayml/stable-diffusion-v1-5`; the card names the CreativeML OpenRAIL-M licence under Model Details.

```quote
Stable Diffusion is a latent text-to-image diffusion model capable of generating photo-realistic images given any text input. [...] The Stable-Diffusion-v1-5 checkpoint was initialized with the weights of the Stable-Diffusion-v1-2 checkpoint and subsequently fine-tuned on 595k steps at resolution 512x512 on "laion-aesthetics v2 5+" and 10% dropping of the text-conditioning to improve classifier-free guidance sampling. [...] Stable Diffusion v1-5 is a latent diffusion model which combines an autoencoder with a diffusion model that is trained in the latent space of the autoencoder. [...] The non-pooled output of the text encoder is fed into the UNet backbone of the latent diffusion model via cross-attention. [...] The loss is a reconstruction objective between the noise that was added to the latent and the prediction made by the UNet.
```

## Remarks

- The model card gives no parameter count and no architecture numbers. The counts are read from the safetensors file `v1-5-pruned-emaonly.safetensors` of the released repository, whose header lists 1145 tensors: 859,520,964 parameters under `model.` (the U-Net), 83,653,863 under `first_stage_model.` (the autoencoder) and 123,060,557 under `cond_stage_model.` (the frozen CLIP text encoder), which sum to 1,066,235,384, and 12,002 more in the scheduler buffers of the same file, 1,066,247,386 in all. The Stable Diffusion repository states the 860M of the U-Net and the 123M of the text encoder, and no total; `parameters` records the 860M of the U-Net, the part the repository names as the model, and the body gives the exact count of the whole checkpoint.
- The architecture is read from the configuration files of the released repository: `unet/config.json` gives `act_fn` silu, `attention_head_dim` 8, `block_out_channels` [320, 640, 1280, 1280], `cross_attention_dim` 768, `in_channels` and `out_channels` 4, `layers_per_block` 2 and `norm_num_groups` 32; the repository's own `v1-inference.yaml` gives the same U-Net in the notation of the Stable Diffusion code, `model_channels` 320, `channel_mult` [1, 2, 4, 4], `num_res_blocks` 2, `num_heads` 8, `attention_resolutions` [4, 2, 1], `transformer_depth` 1 and `context_dim` 768, and the same autoencoder, `ch` 128, `ch_mult` [1, 2, 4, 4], `z_channels` 4. The two agree with the model card's description of the training procedure: a relative downsampling factor of 8, latents of $H/f \times W/f \times 4$, and the non-pooled text-encoder output fed into the U-Net through cross-attention.
- The head dimension of the U-Net's attention varies with the width: the released code computes it from the channel width and the head count at each resolution ($320/8 = 40$, $640/8 = 80$, $1280/8 = 160$), so the number of heads is 8 at every resolution and the head dimension is 40, 80 and 160 at the three levels. `head-dimension` is left empty because the source states no single value; the body states the 8 heads and the widths they run over.
- `layers`, `width`, `ffn-width`, `attention-heads`, `key-value-heads`, `vocabulary`, `context-length` and `tied-embeddings` are left empty: the model is a convolutional U-Net over image latents, not a sequence model, and no source states a block count, a residual-stream width, a feed-forward width, a token vocabulary or a context length for it. `qk-norm` is left empty: the released code normalizes no queries or keys before their product, and no source states a query-key normalization. `layer-pattern` is left empty: every attention block has the same arrangement, self-attention over the spatial positions, cross-attention to the text embeddings and a gated feed-forward block. `positional-encoding` is left empty: the U-Net's attention runs over flattened spatial positions of a convolutional feature map and adds no positional encoding, and the wiki holds no entry that says so.
- `token-mixer` is [[Multi-head attention]]: the attention of the U-Net is multi-head scaled dot-product attention, in the self-attention over the flattened spatial positions and in the cross-attention whose keys and values come from the text encoder; the paper names the mechanism "(multi-head) cross-attention" (Section 4.3.1). Each attention block is followed by a gated feed-forward block, a [[GeGLU]] whose first projection ends in a GELU.
- `activation` is [[SiLU]]: the configuration's `act_fn` is silu, and the released code applies SiLU between the normalizations and convolutions of every residual block and in the output block. The gated feed-forward block after each attention block is a [[GeGLU]], whose first projection ends in a GELU.
- `normalization` is [[Group normalization]]: the configuration's `norm_num_groups` is 32 and the released code builds its normalization as a group normalization with 32 groups; the attention blocks of the U-Net are preceded by the same group normalization. `norm-placement` is left empty: the released code normalizes the input of each convolution inside a residual block, before the convolution, but no source states a placement relative to the blocks, and the arrangement differs from the pre-norm of a transformer block.
- `connection` is [[U-Net skip connection]]: the U-Net of the released code concatenates the downsampled feature map the contracting path left at that resolution with the feature map of the expanding path at the same resolution, and adds a residual connection inside every block; the entry names the skip connection, which is the connection the U-Net is known for.
- The training totals are those of the model card: [[AdamW]], batch size 2048 (32 x 8 x 2 x 4 with gradient accumulation 2), a learning rate warmed up to $10^{-4}$ for 10,000 steps and then kept constant, on 32 x 8 A100 GPUs. `schedule` is left empty: the card states a [[Linear warmup]] of 10,000 steps followed by a constant rate, and no single entry of the schedule family states both; the released code holds the rate constant after the warmup (`f_min` equals `f_max` in `v1-inference.yaml`). `training-tokens` is left empty because the card gives steps and no token count. `precision` is left empty: the card names no training precision, and the released weights are stored in float32.
- `data` records what the card states: the training data of the family is LAION-2B (en) and subsets thereof, and the v1-5 checkpoint was fine-tuned on "laion-aesthetics v2 5+" for 595k steps at 512x512 with 10% dropping of the text-conditioning. The card names no further filter for that subset; the LAION-5B entry describes the dataset it is a subset of.
- `released` is left empty: no source states the month or the day the v1-5 checkpoint first appeared. The CompVis repository first carried the Stable Diffusion v1 checkpoints and their model card on 10 August 2022, offering them for academic research purposes upon request and naming no licence; on 22 August 2022 it released them under the CreativeML OpenRAIL-M licence, with its model card still reading "Proprietary" and listing `sd-v1-1` to `sd-v1-4` only, and its Hugging Face repository named `creativeml-openrail-m` from 20 September 2022. The v1-5 checkpoint belongs to no dated release in any opened source, and the repository of the v1-5 weights itself was created in 2024 as a mirror; the family leaves out a property that the developer has not disclosed.
- `distilled-from` is left empty: the checkpoint was initialized with the weights of the Stable Diffusion v1-2 checkpoint, but no entry of the family trained-model for Stable Diffusion v1-2 exists or is planned, and the property names an entry, not a checkpoint. The body states the initialization.
- `post-training` is left empty: the card describes one fine-tune of the whole model and one stage trained from it, the inpainting checkpoint, which is a separate checkpoint of the family and not a post-training of this one; no post-training method of the family `rl-algorithm` or `loss` is named. `reasoning-mode` is left empty: the card states no reasoning stage.
- The paper [[rombach2022high]] introduces the model class, latent diffusion, and states its own 1.45B-parameter text-to-image model trained on LAION-400M; the Stable Diffusion checkpoints are a different release, trained on a subset of LAION-5B with a frozen CLIP text encoder, and the card is the source of their facts.
- No figure of this wiki plots a released model's architecture or scores, so the page shows none.
