---
type: definition
kind: object
family: trained-model
summary: "Peebles and Xie's diffusion transformer, the largest of its family: 28 adaLN-Zero blocks of width 1152 over patches of the 32×32 VAE latent, class-conditional on ImageNet at 256×256, released as facebook/DiT-XL-2-256."
axis: architecture
source: "[[peebles2022scalable]]"
locator: "Section 3.2, Table 1, Section 4, Appendix A and Table 4"
# Release
developer: Meta AI
released: "2023-01"
open-weights: yes
license: cc-by-nc-4.0
modalities: [image]
config: https://huggingface.co/facebook/DiT-XL-2-256/raw/main/transformer/config.json
# Size
parameters: 675000000
active-parameters:
layers: 28
width: 1152
ffn-width:
head-dimension: 72
attention-heads: 16
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "[[Multi-head attention]] in all 28 blocks"
positional-encoding: "[[Sinusoidal positional encoding]]"
qk-norm:
# Feed-forward
activation: "[[GELU]]"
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
optimizer: "[[AdamW]]"
schedule: "[[Constant learning rate]]"
batch-size: "256"
precision:
multi-token-prediction:
data: "ImageNet, the class-conditional ImageNet generation benchmark at 256x256 resolution, with horizontal flips as the only data augmentation."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**DiT-XL-2** is the largest Diffusion Transformer of Peebles and Xie [[peebles2022scalable]], a latent diffusion model whose backbone is a transformer instead of a convolutional U-Net: the input is the $32\times 32\times 4$ latent of a frozen Stable-Diffusion VAE, patchified at patch size $2$ into a sequence of 256 tokens, and processed by 28 DiT blocks of width 1152 and 16 [[Multi-head attention]] heads of width 72, whose layer-norm gains and shifts are regressed from the embedding of the diffusion timestep and the class label (adaLN-Zero, each block initialized as the identity through its zero-initialized residual scalings), with [[GELU]] (tanh approximation) feed-forward blocks and a linear decoder to the noise and covariance predictions. The name gives the XLarge configuration and the patch size: at $256\times 256$ image resolution the model has 675 million parameters and costs 118.6 Gflops per forward pass, and the paper reports it outperforms all prior diffusion models on class-conditional ImageNet at $256\times 256$ and $512\times 512$, with an FID-50K of 2.27 at the former and 3.04 at the latter, both under classifier-free guidance. It was trained on ImageNet with [[AdamW]] at a constant learning rate of $1\times 10^{-4}$ and no weight decay, batch size 256, for 7M steps at $256\times 256$ resolution, the paper's results using an exponential moving average of the weights with decay 0.9999; Meta released the weights under the cc-by-nc-4.0 licence in January 2023 as facebook/DiT-XL-2-256.

```quote
We explore a new class of diffusion models based on the transformer architecture. We train latent diffusion models of images, replacing the commonly-used U-Net backbone with a transformer that operates on latent patches. [...] our largest DiT-XL/2 models outperform all prior diffusion models on the class-conditional ImageNet 512$\times$512 and 256$\times$256 benchmarks, achieving a state-of-the-art FID of 2.27 on the latter. [...] Our models are named according to their configs and latent patch sizes `p`; for example, DiT-XL/2 refers to the XLarge config and `p=2`. [...] We train class-conditional latent DiT models at $256\times 256$ and $512\times 512$ image resolution on the ImageNet dataset [...] We use a constant learning rate of $1\times 10^{-4}$, no weight decay and a batch size of 256. [...] We use GELU nonlinearities (approximated with tanh) in the core transformer.
```

## Remarks

- The `config` property holds the address of the configuration file of the released weights, `https://huggingface.co/facebook/DiT-XL-2-256/raw/main/transformer/config.json`; the repository has no `config.json` of its own, the pipeline's `model_index.json` naming a `Transformer2DModel` under `transformer/` and an `AutoencoderKL` under `vae/`. The numbers it gives agree with Table 1 of the paper on the 28 layers and the width 1152, and the configuration on the head width: `attention_head_dim` 72, `num_attention_heads` 16, `num_layers` 28, `activation_fn` gelu-approximate, `patch_size` 2, `sample_size` 32, `in_channels` 4, `out_channels` 8 (the noise prediction and the diagonal covariance), `norm_type` ada_norm_zero, `norm_elementwise_affine` false.
- The `parameters` is the 675 M of Table 4 of the paper (the appendix table of all the DiT models, which gives the XL/2 models 675 M params and 118.64 Gflops at $256\times 256$); the paper states no more precise count. The `released` date is the month the weights went out: the Hugging Face repository facebook/DiT-XL-2-256 was created on 2023-01-17, and the arXiv submission of the paper is 2022-12-19. The `license` is the one the model card states, cc-by-nc-4.0.
- The `developer` is Meta AI: the paper's footnote says the work was done during an internship at Meta AI, FAIR Team, and the weights are released under the facebook organisation on Hugging Face. The `modalities` is image: the model generates images conditioned on a class label of ImageNet, and takes a noised latent of shape $32\times 32\times 4$ as its input.
- The `ffn-width` is left empty: the paper does not state the width of the feed-forward blocks and the configuration of the released weights gives no `ffn` key. The `head-dimension` is the 72 of `attention_head_dim` in the released configuration; the paper states no per-head dimension, and the width over the 16 heads gives 1152/16 = 72 as well. The `key-value-heads`, `vocabulary`, `context-length` and `tied-embeddings` are left empty: the model conditions on a class label rather than a text token sequence, no source states these values, and the configuration gives none.
- The `token-mixer` names [[Multi-head attention]]: the blocks are the standard ViT blocks of the paper (Section 3.2, "DiT is based on the Vision Transformer (ViT) architecture"), and the released configuration is a `Transformer2DModel` whose only attention is self-attention (`only_cross_attention` false, `cross_attention_dim` null); the paper's cross-attention variant was tried and not used ("For the rest of the paper, all models will use adaLN-Zero DiT blocks"). Every layer has the same token mixer, and `layer-pattern` says so. The `positional-encoding` is the [[Sinusoidal positional encoding]]: Section 3.2 says "we apply standard ViT frequency-based positional embeddings (the sine-cosine version) to all input tokens". The `qk-norm` is left empty: no source states one.
- The `activation` is the [[GELU]] in its tanh approximation: Appendix A says "We use GELU nonlinearities (approximated with tanh) in the core transformer", and the configuration gives `activation_fn` gelu-approximate. The `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty: every feed-forward block is dense and no mixture-of-experts layer exists, so no source states any of them.
- The `normalization` is left empty: the blocks use adaptive layer norm (adaLN-Zero), whose gains and shifts are regressed from the timestep and class embedding rather than learned as parameters (Section 3.2), and the wiki has no entry for it; the configuration gives `norm_type` ada_norm_zero with `norm_elementwise_affine` false. The `norm-placement` is left empty: the paper does not say where a normalization stands relative to each sub-block. The `connection` is left empty: the paper does not say how the blocks are connected beyond the residual connections of the standard block design of Section 3.2, which the adaLN-Zero residual scalings multiply into, and no adaLN-Zero entry exists to name.
- The `optimizer` is [[AdamW]]: Section 4 says "We train all models with AdamW", citing the decoupled weight decay of Loshchilov and Hutter. The `schedule` is the [[Constant learning rate]]: Section 4 says "We use a constant learning rate of $1\times 10^{-4}$" and "we did not find learning rate warmup nor regularization necessary". The `batch-size` is 256 images per step, the global batch size of Section 4 and of Table 4. The `training-tokens` is left empty: the paper reports the training in iterations (7M steps at $256\times 256$, Table 4) and states no number of tokens. The `precision` is left empty: the paper states no number format, only that the models are implemented in JAX and trained on TPU-v3 pods. The `multi-token-prediction` is left empty: the training objective is a mean-squared error on the diffusion noise (Section 3.1), not the prediction of several tokens. The `data` describes what Section 4 says of the training data: class-conditional ImageNet at $256\times 256$, horizontal flips the only augmentation.
- The `post-training`, `reasoning-mode` and `distilled-from` are left empty: the paper describes no post-training beyond the training it reports, and the model card describes no fine-tuned variant.
