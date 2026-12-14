---
type: definition
kind: object
family: trained-model
summary: "Microsoft's sequence-to-sequence vision foundation model of 2023 that captions, detects, grounds and segments from an image and a text prompt, the large variant of 771 million parameters, released as microsoft/Florence-2-large."
axis: architecture
source: "[[xiao2023florence]]"
locator: "Sections 1, 3 and 6.1; Table 15; the model card for the licence, the date the repository was created and the continued pre-training of the released checkpoint"
# Release
developer: Microsoft
released: "2024-06-15"
open-weights: yes
license: MIT
modalities: [image, text]
config: https://huggingface.co/microsoft/Florence-2-large/raw/main/config.json
# Size
parameters: 776721497
active-parameters:
layers: 24
width: 1024
ffn-width: 4096
head-dimension: 64
attention-heads: 16
key-value-heads: 16
vocabulary: 51289
context-length: 4096
tied-embeddings: yes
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
norm-placement: post
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "3072 images per mini-batch for the large model, at an image size of 384 by 384 pixels, then 768 by 768 in the high-resolution tuning"
precision: [fp16]
multi-token-prediction: no
data: "FLD-5B: 126 million images from ImageNet-22k, Object 365, Open Images, Conceptual Captions and LAION, annotated by a data engine of specialist models with 5.4 billion annotations in total, 500 million text annotations, 1.3 billion region-text annotations and 3.6 billion text-phrase-region annotations; the weights are initialized from UniCL for the image encoder and from BART for the multi-modality encoder-decoder"
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**Florence-2 Large** is Microsoft's open-weight vision foundation model of 2023, the large variant Florence-2-L of the Florence-2 family, released on Hugging Face as `microsoft/Florence-2-large`: it takes an image and a text prompt that names the task and writes the answer as text, be it a caption, a list of bounding boxes with category labels, or the vertices of a segmentation polygon, with regions written as coordinates quantized into 1,000 bins and tokenized as location tokens. What is particular about it is that one sequence-to-sequence model does captioning, object detection, grounding and segmentation with no task-specific head: every annotation of its training set FLD-5B is standardized into text and every task is trained with the language-modeling objective

$$\mathcal{L}(\theta) = -\sum_{i=1}^{|u|} \log P_\theta(u_i \mid u_{<i}, x),$$

where $x$ is the input, made from the image and the prompt, $u_1, \dots, u_{|u|}$ are the tokens of the target sequence, and $P_\theta$ is the probability that the model with parameters $\theta$ assigns to each token given the tokens before it and the input. The model is a DaViT image encoder of 360 million parameters, whose four stages of widths 256, 512, 1,024 and 2,048 hold 1, 1, 9 and 1 dual-attention blocks of 8, 16, 32 and 64 heads, joined through a linear projection and a [[Layer normalization (definition)|layer normalization]] to a BART-large-scale multi-modality encoder-decoder of 410 million parameters: 12 encoder blocks and 12 decoder blocks of width 1,024, each with [[Multi-head attention]] of 16 heads of dimension 64 and a feed-forward block of width 4,096 with [[GELU]] activations, [[Layer normalization (definition)|layer normalization]] after each sub-block on the [[Residual connection|residual connections]], learned absolute position embeddings over a vocabulary of 51,289 tokens that extends the byte-pair encoding of BART with the location tokens. The released weights hold 776,721,497 parameters in all, trained with [[AdamW]] at a maximum learning rate of $10^{-5}$ and [[Cosine decay]] over 3 billion effective training samples of images at 384 by 384 pixels, followed by high-resolution tuning at 768 by 768 on 0.1 billion samples for the large model; the checkpoint on Hugging Face is a continued-pretrained version of it with a context of 4,096 positions, trained on 0.1 billion more samples as its model card states.

> [!notation]
> - $u$ — the target sequence: its tokens $u_1, \dots, u_{|u|}$ are what the model is trained to generate, text or the coordinates of a region written as location tokens, and $|u|$ is its number of tokens. The source writes the target `y`.
> - $P_\theta$ — the probability that the model with parameters $\theta$ assigns to a token given the tokens before it and the input $x$.

```quote
We present the foundation model Florence-2, designed for universal representation learning, capable of handling various vision tasks with a single set of weights and a unified architecture. [...] Florence-2 employs a sequence-to-sequence learning paradigm [77], integrating all tasks, described in Section 2, under a common language modeling objective. The model takes images coupled with task-prompt as task instructions, and generates the desirable results in text forms. [...] Given the input $x$ combined from the image and the prompt, and the target $y$, we use the standard language modeling with cross-entropy loss for all the tasks.
```

## Remarks

- The entry is the released checkpoint `microsoft/Florence-2-large`, the repository the hub names. Its model card says it is "a continued pretrained version of Florence-2-large model with 4k context length, only 0.1B samples are used for continue pretraining", that the OCR task was updated with a line separator, and that its COCO object detection AP is 39.8; the card gives no date, so `released` records the 15 June 2024 on which the Hugging Face repository was created, the first version of the weights. The paper gives no release date. The licence is the MIT licence that the card and the repository's `LICENSE` file state.
- The paper gives the two sizes as Florence-2-B with 232 million parameters and Florence-2-L with 771 million (Section 6.1), and Table 15 gives the configuration of the large model: the DaViT image encoder with stage widths 256, 512, 1,024 and 2,048, block counts 1, 1, 9 and 1, heads and groups 8, 16, 32 and 64, 360M parameters, and the encoder-decoder with 12 encoder layers, 12 decoder layers, width 1,024 and 410M parameters. The safetensors record of the released weights counts 776,721,497 parameters in all — the vision tower 360,632,320, the language model 413,682,777, the image projection 2,097,152 and the position and temporal embeddings 309,248 — which is the exact counterpart of the paper's rounded 771 million; the entry takes the exact total, and the shapes of the tensors confirm the Table 15 numbers: 12 encoder and 12 decoder layers, projections of 1,024 by 1,024, feed-forward layers of 1,024 by 4,096, and four vision stages of widths 256, 512, 1,024 and 2,048 with 1, 1, 9 and 1 blocks.
- `layers` is 24, the encoder and the decoder blocks of the multi-modality encoder-decoder together, as the entry for [[BART]] counts them; the 12 blocks of the DaViT image encoder are a separate stack that no property of this family names, and the paragraph and these remarks describe it. `width` is the 1,024 of the encoder-decoder, the residual stream that writes the text. The configuration names the encoder-decoder as a BART of type `facebook/bart-large` in its class documentation, and the paper says the weights are initialized from BART (Section 6.1).
- `token-mixer` is [[Multi-head attention]]: the configuration names 16 attention heads for the encoder and 16 for the decoder with a width of 1,024 and no key-value head count, so `head-dimension` is 64 and `key-value-heads` is 16, as the full-width key and value projections of the safetensors files confirm. Every block uses the same attention, so `layer-pattern` is left empty. The vision encoder's windowed dual attention has no entry of the catalogue, written or planned, and `token-mixer` names the mixers of the encoder-decoder alone.
- `positional-encoding` is [[Learned absolute position embeddings]]: the configuration's `max_position_embeddings` is 4,096, which the model card calls the 4k context length of the released checkpoint, and the safetensors files hold learned position embeddings of 4,098 rows for the encoder and the decoder, the two extra rows the BART convention pads. The paper states no context length and no positional encoding. `qk-norm` is left empty: no source states a normalization of the queries and the keys before their product.
- `activation` is [[GELU]], `normalization` is [[Layer normalization (definition)]] and `norm-placement` is post, all from the configuration, which sets `activation_function` to `gelu` and keeps the BART convention of the layer normalization after each sub-block, and from the paper, which applies a linear projection and a layer normalization to the vision tokens for dimensionality alignment (Section 3). `connection` is [[Residual connection]], the connections of the standard transformer blocks the paper calls them.
- The configuration's `vocab_size` is 51,289, the vocabulary of BART's byte-pair encoding extended with the location tokens that represent regions quantized into 1,000 bins (Section 3, "Task formulation"); the safetensors files hold one shared embedding of 51,289 rows and no separate output matrix, so `tied-embeddings` is yes and `vocabulary` is 51,289. The tokenizer's `model_max_length` is 1,024, the length the original Florence-2 was made for; the released checkpoint was continued-pretrained to the 4,096 positions of its configuration, and the entry records the configuration.
- `optimizer` is [[AdamW]] and `schedule` is [[Cosine decay]], which Section 6.1 names: AdamW with cosine learning rate decay, a maximum learning rate of $10^{-5}$ for the large model and a linear warm-up over the first 5,000 steps; the [[Linear warmup]] part of the schedule has no property to name it beside the decay, so the body and this remark carry it. `batch-size` gives the large model's mini-batch of 3,072 images at 384 by 384 pixels and the high-resolution tuning at 768 by 768. `precision` takes fp16: the paper says it used DeepSpeed and mixed precision, and the model card says all the models were trained with float16, as the configuration's `torch_dtype` and the F16 tensors of the released weights confirm. `training-tokens` is left empty: the model is not a language model, and Section 6.1 counts the training as 3 billion effective training samples of images, with 0.1 billion more at the higher resolution, not as a token count. `multi-token-prediction` is no: the decoder generates the answer autoregressively, one token at a time, under the language-modeling loss of Equation 1, and no source states an objective that predicts more than the next token.
- `data` names FLD-5B and its provenance as Sections 4 and 6.1 state it: 126 million images gathered from ImageNet-22k, Object 365, Open Images, Conceptual Captions and LAION, annotated by a data engine of specialist models into 5.4 billion annotations in total — 500 million text annotations, 1.3 billion region-text annotations and 3.6 billion text-phrase-region annotations — with the image encoder initialized from UniCL and the encoder-decoder from BART. The paper gives no breakdown of the images by source, so `data` names the five sources without splitting the 126 million.
- `post-training` is left empty: the paper describes no post-training of the released model beyond the pre-training and the high-resolution tuning of Section 6.1, and no reinforcement learning from human feedback, no reward model and no training on human preferences; the fine-tuning of Section 6.3 on public supervised datasets produces the separate generalist checkpoints `Florence-2-base-ft` and `Florence-2-large-ft`, not the released checkpoint, and the continued pre-training of the released weights that the model card describes is not a post-training method of either family this property takes. `reasoning-mode` is none: neither the paper nor the card describes any mode in which the model reasons at length before it answers. `distilled-from` is left empty: no part of the model is trained on the outputs of another model of the catalogue.
- The configuration has no expert keys and no source describes routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty; every parameter acts on a token, but no source states the count, so `active-parameters` is left empty too.
- The source writes the target as `y` and its tokens as `y_i`; the wiki reserves $y$ for the label of a training example, so the body writes the tokens of the target sequence $u_1, \dots, u_{|u|}$, as the entry for [[BART]] does for its own language-modeling loss. The source's `x` for the input is the wiki's $x$ and its `θ` the wiki's $\theta$.
- The wiki holds no entry of the catalogue for the DaViT image encoder, for UniCL or for the location-token vocabulary of the task formulation, written or planned, and none of the three can be named by a property; the paragraph and these remarks name them instead. This is a statement about the catalogue and not a claim of the paper, which names the encoder and the initialization but gives neither an entry to point at.