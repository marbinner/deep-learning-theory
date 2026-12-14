---
type: definition
kind: object
family: trained-model
summary: "DeepMind's visual language model of 2022 for few-shot learning from interleaved images and text."
axis: architecture
source: "[[alayrac2022flamingo]]"
locator: "Section 2 and its subsections 2.1-2.4, Tables 4 and 5, Appendices A.1.4, B.1 and E"
# Release
developer: DeepMind
released: "2022-03"
open-weights: no
modalities: [text, image, video]
# Size
parameters: 8e10
layers: 80
width: 8192
ffn-width: 32768
head-dimension: 128
attention-heads: 64
vocabulary: 32000
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "1 gated cross-attention dense block after every 7th frozen LM block"
# Feed-forward
activation: "[[Squared ReLU]]"
# Residual stream
connection: "[[Residual connection]]"
# Pretraining
optimizer: "[[AdamW]]"
precision: [bf16, fp32]
data: "M3W (43M webpages of interleaved text and images), ALIGN (1.8B image-text pairs), LTIP (312M image-text pairs), VTP (27M video-text pairs), with dataset weights 1.0, 0.2, 0.2, 0.03"
# Post-training
review: draft
---

**Flamingo** (Flamingo-80B) is a visual language model of DeepMind, reported in [[alayrac2022flamingo]]: it takes as input a sequence of text tokens interleaved with images or videos and outputs free-form text, and adapts to a new visual task by in-context few-shot prompting with interleaved examples, without fine-tuning. It models the likelihood of the text $c$ given the interleaved visual inputs $v$ as

$$p(c \mid v) = p(c_1 \mid v_{\leq 1}) \cdots p(c_T \mid c_{<T}, v_{\leq T})$$

where $c_s$ is the $s$-th language token, $c_{<s}$ the preceding tokens and $v_{\leq s}$ the images and videos preceding that token. The architecture bridges two pretrained and frozen models: the vision encoder is a Normalizer-Free ResNet (NFNet-F6) pretrained with a two-term contrastive objective, and the language model is the frozen [[Chinchilla]] transformer; between them a trainable Perceiver Resampler maps the variable number of visual features of each image or video to a fixed number of 64 visual tokens, and newly initialised gated cross-attention dense blocks, trained from scratch, are interleaved between the frozen LM blocks so that a text token cross-attends to the visual tokens of the last preceding image or video only. The output of each new block is multiplied by $\tanh(\alpha)$, with $\alpha$ a layer-specific learnable scalar initialized to $0$, so that the model output matches that of the pretrained LM at initialization. The whole model has 80 billion parameters, of which about 90% are frozen: the frozen Chinchilla LM contributes 80 layers of width 8192, 64 attention heads of dimension 128 and a feed-forward width of 32768, with a vocabulary of 32,000 SentencePiece tokens; the trainable gated cross-attention dense blocks use the [[Squared ReLU]] activation, as does the Perceiver Resampler, while the frozen LM uses [[GELU]]. It was trained on a mixture of four web-scraped datasets — M3W (interleaved text and images from about 43 million webpages), ALIGN (1.8 billion image-text pairs), LTIP (312 million image-text pairs) and VTP (27 million video-text pairs) — by minimizing a weighted sum of the per-dataset expected negative log-likelihoods of the text given the visual inputs, with [[AdamW]], weights $1.0$, $0.2$, $0.2$ and $0.03$ on the four datasets.

```quote
Flamingo models the likelihood of text $y$ conditioned on interleaved images and videos $x$ as follows: [...] where $y_\ell$ is the $\ell$-th language token of the input text, $y_{<\ell}$ is the set of preceding tokens, $x_{\leq\ell}$ is the set of images/videos preceding token $y_\ell$ in the interleaved sequence and $p$ is parametrized by a Flamingo model. [...] We freeze the pretrained LM blocks, and insert gated cross-attention dense blocks (Figure 4) between the original layers, trained from scratch. To ensure that at initialization, the conditioned model yields the same results as the original language model, we use a $\tanh$-gating mechanism [41]. This multiplies the output of a newly added layer by $\tanh(\alpha)$ before adding it to the input representation from the residual connection, where $\alpha$ is a layer-specific learnable scalar initialized to $0$ [4]. [...] It takes as input a variable number of image or video features from the vision encoder and produces a fixed number of visual outputs (64), [...] At a given text token, the model attends to the visual tokens of the image that appeared just before it in the interleaved sequence, rather than to all previous images [...] The largest model containing 80 billion parameters is trained on $1536$ chips for 15 days and sharded across 16 devices.
```

> [!notation]
> - $c$ — the text the model generates; $c_s$ its $s$-th token, $c_{<s}$ the tokens before it. The source writes `y`.
> - $v$ — the interleaved images and videos that precede the text; $v_{\leq s}$ the ones preceding token $c_s$. The source writes `x`.
> - $s$ — the index of a generated token, from 1 to $T$.
> - $T$ — the number of tokens of the generated text. The source writes it `L`.
> - $\alpha$ — the layer-specific learnable scalar of the $\tanh$ gate on the output of a gated cross-attention dense block, initialized to 0. The source writes `\alpha`.

## Remarks

- The source calls the largest model simply *Flamingo* and the family Flamingo-3B, Flamingo-9B and Flamingo-80B; the numbers of this entry are those of the largest, built on the frozen 70B [[Chinchilla]] (Table 5). Its total parameter count is reported as `.80B` in Table 5 and as "80 billion parameters" in Appendix B.1.2, which is why `parameters` is `8e10`; the report gives no exact count. The Chinchilla LM it builds on is 80 layers of width 8192 with 64 heads and a feed-forward width of four times the width (Table 4 of [[alayrac2022flamingo]] agrees with the entry [[Chinchilla]], which reads the same numbers from [[hoffmann2022training]]), so the frozen-LM part of `layers`, `width`, `ffn-width`, `head-dimension` and `attention-heads` is the language model's; the Perceiver Resampler has its own transformer of 6 layers, width 1536 and 16 heads (Table 4), which no property of this family describes, and the gated cross-attention dense blocks have 12 layers, width 8192 and 64 heads (Table 4) without the entry saying so.
- The frozen LM is a decoder, and the new cross-attention blocks take their keys and values from the visual features while the queries come from the language inputs (Figure 4); the entry names the token mixer as [[Multi-head attention]], the family the wiki holds for scaled dot-product attention, and says nothing of the cross-attention pattern itself.
- The report does not name the normalization layers, the positional encoding, the query-key normalization, the batch size, the number of training tokens or the context length of the final models; the batch sizes "depend on the setting", and the training runs are 500k steps (Appendix B.1.2), so `training-tokens` and `batch-size` are left empty. The frozen LM is Chinchilla, whose report does not name its normalization or positional encoding either.
- The entry leaves `open-weights` as `no` because the paper's NeurIPS reproducibility checklist answers the question of releasing code, data and results with "[No] The code and the data are proprietary" (the Checklist section of the source), and the paper publishes no weights and no licence anywhere; the model card (Appendix E, Table 13) adds that the model "was developed for research purposes only". The hub that plans this entry already says its weights are not released.
- The report says nothing about a reasoning mode, so `reasoning-mode` is left empty. The paper does describe the frozen LM as performing "a basic form of reasoning" (Section 1) and reports that in qualitative examples "Flamingo can do at least one step of implicit inference" (Appendix C.1), but says nothing about a reasoning mode or its absence.
- The `activation` property names the activation of the trainable feed-forward blocks: the frozen LM was trained with [[GELU]], while the trainable transformer layers — the gated cross-attention dense blocks and the Perceiver Resampler — use the [[Squared ReLU]] activation, which the source reports as outperforming GeLU (Table 4 and Appendix A.1.4).
- `layer-pattern` says how the gated cross-attention dense blocks alternate with the frozen LM blocks: every seventh for this model (Appendix B.1.1), "before every seventh transformer block" from the very first layer.
- `precision`: all trained parameters and optimizer accumulators are stored and updated in float32; activations and gradients are computed in bfloat16, and the frozen parameters are stored and applied in bfloat16 (Appendix B.1.2).
- The `data` property lists the four training datasets and their weights $\lambda_m$ of 1.0, 0.2, 0.2 and 0.03 on M3W, ALIGN, LTIP and VTP (Appendix B.1.2); M3W is built from about 43 million webpages (Section 2.4), ALIGN from 1.8 billion image-text pairs, LTIP from 312 million and VTP from 27 million videos. None of the four has an entry of the catalogue, and none is planned on a hub.
- `released` is the model card's "Model Date: March 2022" (Appendix E, Table 13).
- The model card (Table 13) gives the tokenizer as a SentencePiece tokenizer with a vocabulary size of 32,000; the report does not say whether the input embedding and the output layer share weights, so `tied-embeddings` is left empty.
