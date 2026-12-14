---
type: definition
kind: object
family: trained-model
summary: "DALL-E 2 (unCLIP), OpenAI's text-to-image model of April 2022, generates an image from a caption by first generating a CLIP image embedding with a prior and then the image with a diffusion decoder; its weights are not released."
axis: architecture
source: "[[ramesh2022hierarchical]]"
locator: "Abstract"
# Release
developer: OpenAI
released: "2022-04"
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
optimizer: "[[AdamW]]"
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The DALL-E dataset of image-text pairs (approximately 250M images) for the decoder, the upsamplers and the prior; the CLIP encoder is trained on the CLIP and DALL-E datasets together (approximately 650M images). The contents of the DALL-E dataset are not named."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**DALL-E 2** is OpenAI's text-to-image model of April 2022, the system the paper of [[ramesh2022hierarchical]] calls unCLIP because it generates images by inverting the CLIP image encoder: a prior generates a CLIP image embedding from a text caption — either autoregressively over quantized principal components of the embedding or as a diffusion model over the continuous embedding — and a diffusion decoder generates the image conditioned on that embedding, with two upsamplers taking it from $64\times 64$ to $256\times 256$ and then to $1024\times 1024$ ([[ramesh2022hierarchical]], Sections 2 and 2.1). The decoder is the 3.5-billion-parameter GLIDE architecture, and the paper's own comparison reports that the diffusion prior outperforms the autoregressive prior at comparable model size and reduced training compute, reaching a zero-shot FID of 10.39 on MS-COCO 256x256 ([[ramesh2022hierarchical]], Sections 5.1 and 5.4). Its weights are not released: the paper says nothing about releasing the weights or the code of the models it trains, and names the system only as the DALL·E 2 Preview platform, the first deployment of an unCLIP model (Section 7).

```quote
Contrastive models like CLIP have been shown to learn robust representations of images that capture both semantics and style. To leverage these representations for image generation, we propose a two-stage model: a prior that generates a CLIP image embedding given a text caption, and a decoder that generates an image conditioned on the image embedding. We show that explicitly generating image representations improves image diversity with minimal loss in photorealism and caption similarity. Our decoders conditioned on image representations can also produce variations of an image that preserve both its semantics and style, while varying the non-essential details absent from the image representation. Moreover, the joint embedding space of CLIP enables language-guided image manipulations in a zero-shot fashion. We use diffusion models for the decoder and experiment with both autoregressive and diffusion models for the prior, finding that the latter are computationally more efficient and produce higher-quality samples.
```

## Remarks

- The report describes the paper's models: it reports their model and training hyperparameters in Table 3, and the production version it trained additionally, with similarly sized models of modified architectures, trained for longer on a larger dataset filtered for aesthetic quality and safety, has no numbers in the paper (Appendix C). The properties below are those of the paper's models.
- `released` is 2022-04, the month the paper first appeared on arXiv (2022-04-13); the paper gives no separate release date for the model.
- `open-weights` is `no`: the paper says nothing about releasing the weights or the code of the models it trains, and names the system only as the DALL·E 2 Preview platform, the first deployment of an unCLIP model (Section 7). `license` and `config` are left empty for the same reason.
- `modalities` records text: the model takes a text caption as input and returns an image. The image is the output, and the property records the input.
- The Size properties are left empty: the report gives a parameter count only for the decoder, the 3.5-billion-parameter GLIDE architecture, and for the prior only widths, depths and head counts in its training appendix; it states no parameter count for the model as a whole, and the entry does not add the parts up. The upsamplers use only spatial convolutions and no attention, and the priors are Transformers with a causal attention mask, but the report names no token mixer, positional encoding, normalization, activation or connection for the model, so those properties are left empty rather than guessed.
- `optimizer` is [[AdamW]]: the report says all models were trained with Adam with corrected weight decay, which is the decoupled weight decay that [[AdamW]] applies (Appendix C). `schedule`, `batch-size`, `precision` and `training-tokens` are left empty: the report gives per-model batch sizes and learning rates in its training appendix but no schedule, no number format and no token count, and the property describes the model, which has several components trained separately.
- `data` names what the report states: the decoder, upsamplers and prior are trained only on the DALL-E dataset of approximately 250M images, and the CLIP encoder on the CLIP and DALL-E datasets together, approximately 650M images; the report does not name the contents of the DALL-E dataset (Appendix C).
- `post-training`, `reasoning-mode` and `distilled-from` are left empty: the report describes no post-training procedure, reasoning mode or distillation.