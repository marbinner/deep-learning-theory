---
type: definition
kind: object
family: trained-model
summary: "Google's closed text-to-image diffusion model of 2022: a frozen T5-XXL text encoder conditions a cascade of three U-Net diffusion models that generate a 64x64 image and super-resolve it to 1024x1024."
axis: architecture
source: "[[sahariac2022photorealistic]]"
locator: "Abstract; Section 2; Section 4.1; Appendix F"
# Release
developer: Google
released:
open-weights: no
license:
modalities: [text]
config:
# Size
parameters:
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
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation:
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization:
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer: "[[Adafactor]]"
schedule: "[[Linear warmup]]"
batch-size: "2048 images"
precision:
multi-token-prediction:
data: "a combination of internal datasets, with about 460 million image-text pairs, and the publicly available LAION dataset, with about 400 million image-text pairs"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Imagen** is Google's text-to-image diffusion model that [[sahariac2022photorealistic]] presents, a cascade of conditional diffusion models that turns the embeddings of a frozen [[T5]] text encoder into images of increasing resolution: a base model synthesises a $64\times 64$ image from the text embeddings, and two super-resolution models take it to $256\times 256$ and then to $1024\times 1024$, each conditioned on the text embedding sequence by cross attention ([[sahariac2022photorealistic]], Section 1). The base model adapts the U-Net architecture of Nichol and Dhariwal (2021) for $64\times 64$ synthesis: it is conditioned on text through a pooled embedding vector added to the diffusion timestep embedding, and through cross attention over the whole sequence of text embeddings at several resolutions, with [[Layer normalization (definition)|layer normalization]] on the text embeddings in the attention and pooling layers; the paper trains a 2-billion-parameter version of it, and its architecture dict gives `embed_dim` 512, `channel_mult` $[1,2,3,4]$, `num_res_blocks` 3, `attn_resolutions` $[32,16,8]$, `per_head_channels` 64 and the BigGAN residual-block type (Section 2.5; Appendix F.1). The two super-resolution models use the Efficient U-Net, the paper's modified version of the U-Net it adapts from Nichol and Dhariwal (2021) and from Palette, which shifts parameters from the high-resolution blocks to the low-resolution ones, scales the skip connections by $1/\sqrt{2}$, and reverses the order of the downsampling and upsampling operations to improve the speed of the forward pass: a 600M-parameter model from $64\times 64$ to $256\times 256$ and a 400M-parameter model from $256\times 256$ to $1024\times 1024$, the latter without self-attention but with the text cross-attention the paper calls critical (Section 2.5; Appendix B.1, F.2, F.3). Every diffusion model uses classifier-free guidance, trained unconditionally by zeroing out the text embeddings with 10% probability, and both super-resolution models use noise conditioning augmentation, which the paper finds critical for generating high-fidelity images (Sections 2.2 to 2.4). Sampling uses dynamic thresholding, the paper's new technique which, over static or no thresholding, gives significantly better photorealism and image-text alignment especially at large guidance weights — 1.35 for the base model and 8.0 for the super-resolution models (Sections 2.3, 4.2, 4.4). The three models were trained for 2.5 million steps at a batch size of 2048 on a combination of internal datasets, with about 460 million image-text pairs, and the publicly available [[LAION-400M]] dataset, with about 400 million image-text pairs; the base model used [[Adafactor]] and the super-resolution models [[Adam]], both under a [[Linear warmup|linear warmup]] of 10,000 steps to a peak rate of $10^{-4}$ followed by a cosine decay (Section 4.1; Appendix F.1 to F.3). Imagen reached a state-of-the-art zero-shot FID of 7.27 on MS-COCO without training on COCO, better than models trained on COCO such as Make-A-Scene (7.6 in the text of Section 1, 7.55 in Table 1), and human raters found its samples on par with the COCO reference images in image-text alignment (Section 1, Section 4.2, Table 1). Google did not release the code or a public demo, citing the potential of generative methods for malicious purposes and the concerns of social and cultural exclusion and bias that the training data raise (Section 6).

```quote
We present Imagen, a text-to-image diffusion model with an unprecedented degree of photorealism and a deep level of language understanding. [...] Our key discovery is that generic large language models (e.g. T5), pretrained on text-only corpora, are surprisingly effective at encoding text for image synthesis: increasing the size of the language model in Imagen boosts both sample fidelity and image-text alignment much more than increasing the size of the image diffusion model. Imagen achieves a new state-of-the-art FID score of 7.27 on the COCO dataset, without ever training on COCO, and human raters find Imagen samples to be on par with the COCO data itself in image-text alignment.
```

## Remarks

- `parameters` is left empty: the paper gives the size of each of the three models — a 2-billion-parameter base $64\times 64$ model and 600M- and 400M-parameter super-resolution models ("we train a 2B parameter model for the $64\times 64$ text-to-image synthesis, and 600M and 400M parameter models for ... super-resolution respectively", Section 4.1) — and no single count for the cascade as a whole; the property asks how many parameters the model has in all, and the paper states no number for the cascade. The three sizes are carried in the body.
- `released` is left empty: the paper states that the model was not released — "These considerations inform our decision to not to release code or a public demo" and "an awareness of the limitations of our training data guide our decision not to release Imagen for public use" (Section 6) — so there is no release date to record; the only date the paper carries is its arXiv submission stamp of 23 May 2022, which is the date the work became public, not the date a model was released.
- `open-weights` is `no` and `license` is left empty: the paper's Limitations section states the decision — "These considerations inform our decision to not to release code or a public demo" — and no weights or configuration file were published. As a check outside the paper, the Hugging Face model search returns no model of Google's under the name Imagen; the unqualified search returns only other people's models of that name, such as a third-party reimplementation, none of Google's.
- `modalities` is `[text]`: the model takes text and generates images, and the property names what it takes as input.
- The base model's `res_block_type` is `"biggan"` in the architecture dict of Appendix F.1, the BigGAN residual block; the entry links it as the paper's own term, not as a property of the catalogue.
- `connection` is left empty: the paper names no connection of its own beyond the U-Net it adapts, whose BigGAN residual blocks the [[U-Net]] entry does not describe — that entry is a different U-Net of the same name, with batch normalization and no residual blocks; the Efficient U-Net of Appendix B.1 modifies the paper's U-Net (parameters moved to the low-resolution blocks, skip connections scaled by $1/\sqrt{2}$, reversed order of downsampling and upsampling), but the paper names no connection of the catalogue for it, and there is no entry for the Efficient U-Net to link.
- `optimizer` names [[Adafactor]]: the paper uses Adafactor for the base $64\times 64$ model "because initial comparisons with Adam suggested similar performance with much smaller memory footprint for Adafactor", and [[Adam]] for the super-resolution models "as we found Adafactor to hurt model quality in our initial ablations" (Section 4.1); the property is single-valued, so it names the base model's optimizer, and the body carries both.
- `schedule` names [[Linear warmup]]: the learning rate follows `optax.warmup_cosine_decay_schedule` with `init_value` 0.0, `peak_value` 1e-4, `warmup_steps` 10000 and `decay_steps` 2500000 for all three models (Appendix F.1 to F.3); [[Linear warmup]] is the rule of its first stage, and the body carries the peak and the decay length. There is no single entry for the warmup-then-cosine combination.
- `batch-size` is 2048, the value Section 4.1 gives for all three models; the paper gives no unit for the batch, and since every model synthesises or super-resolves images, "images" is the reading this entry gives.
- `precision` is left empty: the paper states no number format for training.
- `data` is the mixture of Section 4.1: internal datasets with about 460 million image-text pairs, plus the publicly available LAION dataset with about 400 million pairs; the paper cites [[schuhmann2021laion]] for LAION and names no other public corpus. The paper gives one training-data statement for all three models and none per model.
- The diffusion training of the base model and of the $64\times 64 \to 256\times 256$ model uses a cosine noise schedule with continuous time steps $t\sim\operatorname{Unif}(0,1)$; the $256\times 256 \to 1024\times 1024$ model uses a 1000-step linear noise schedule from $10^{-4}$ to $0.02$ (Appendix F.1 to F.3).
- `layers`, `width`, `ffn-width`, `head-dimension`, `attention-heads`, `key-value-heads`, `vocabulary`, `context-length`, `tied-embeddings`, `token-mixer`, `layer-pattern`, `positional-encoding`, `qk-norm`, `activation`, `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers`, `normalization`, `norm-placement`, `training-tokens`, `multi-token-prediction`, `post-training`, `reasoning-mode` and `distilled-from` are left empty: the paper states none of them for the cascade. The architecture dicts of Appendix F give the per-resolution channel counts of the Efficient U-Net (128, 256, 512, 1024 with 2, 4, 8 and 8 residual blocks) and 8 attention heads at the lowest resolution, but give no layer count or residual-stream width, and no token-mixer entry of the catalogue matches a convolutional U-Net, so no single number is read from them.
- The base model is conditioned on text by a pooled embedding vector added to the timestep embedding and by cross attention over the text sequence at resolutions $[32,16,8]$ with attention pooling of the features (`feature_pooling_type` `attention`, `text_cross_attn_res` $[32,16,8]$, Appendix F.1); the $256\times 256 \to 1024\times 1024$ model removes the self-attention layers but keeps the text cross-attention (Section 2.5). The paper's text encoder is a frozen T5-XXL; the paper finds that scaling the text encoder improves quality more than scaling the diffusion model, and that human raters prefer the T5-XXL encoder over a CLIP text encoder on DrawBench prompts, the 200-prompt benchmark the paper introduces (Section 2.1, Appendix D.1).
- The paper reports a zero-shot FID-30K of 7.27 on MS-COCO (Table 1), and a human evaluation on COCO in which raters preferred Imagen's samples to the reference images for photorealism in 39.5 ± 0.75% of comparisons (Table 2), with an image-text alignment score of 91.4 against 91.9 for the references (Table 2); the text of Section 4.2 states a 39.2% photorealism preference rate for the same comparison, and the paper does not reconcile the two, and it states that human raters prefer Imagen over VQ-GAN+CLIP, Latent Diffusion Models, GLIDE and DALL-E 2 on DrawBench in both sample quality and image-text alignment (Abstract, Section 4.3).