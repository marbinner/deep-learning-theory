---
type: definition
kind: object
family: trained-model
summary: "Salesforce's vision-language model of 2023 that bridges a frozen image encoder and a frozen OPT-2.7b language model with a trainable Querying Transformer, 3,744,761,856 parameters."
axis: architecture
source: "[[li2023blip2]]"
locator: "Sections 3.1, 3.3, 3.4 and Table 2"
# Release
developer: Salesforce
released: "2023-02-06"
open-weights: yes
license: "MIT"
modalities: [image, text]
config: https://huggingface.co/Salesforce/blip2-opt-2.7b/raw/main/config.json
# Size
parameters: 3744761856
active-parameters:
layers: 32
width: 2560
ffn-width: 10240
head-dimension: 80
attention-heads: 32
key-value-heads: 32
vocabulary: 50304
context-length: 2048
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
qk-norm:
# Feed-forward
activation: "[[ReLU]]"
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
schedule: "[[Cosine decay]]"
batch-size: "1680 images in the first stage and 1920 in the second, the ViT-g variant"
precision: [fp16]
multi-token-prediction: false
data: "129 million images from COCO, Visual Genome, CC3M, CC12M, SBU and 115 million from LAION400M, with CapFilt synthetic captions ranked by a CLIP ViT-L/14; the image encoder and the language model are kept frozen and only the Querying Transformer is trained"
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**BLIP-2** is Salesforce's open-weight vision-language model of 2023, the released checkpoint `Salesforce/blip2-opt-2.7b` on Hugging Face, that reads an image and a text prompt and writes text back. What is particular about it is that both unimodal models are frozen and only a small trainable bridge between them is trained: a frozen image encoder, the ViT-g/14 of EVA-CLIP, and a frozen large language model, OPT-2.7b, are connected by the Querying Transformer (Q-Former), a 188-million-parameter BERT-base-scale transformer that turns the image into a fixed set of 32 query embeddings of width 768 and hands them, through a fully-connected layer that projects them to the width of the language model, to OPT-2.7b as soft visual prompts prepended to the text. The Q-Former is the only part trained, in two stages: first against the frozen image encoder with image-text contrastive, image-grounded text generation and image-text matching objectives, then against the frozen language model with the language modeling loss. The numbers of the architecture below are those of the OPT-2.7b decoder that the released weights hold, read from the repository's configuration and from the shapes of its safetensors files: 32 blocks of width 2560, [[Multi-head attention]] with 32 heads of dimension 80 and one key and value head per query head, feed-forward blocks of width 10240 with [[ReLU]] activations, [[Layer normalization (definition)|layer normalization]] before every sub-layer on top of the [[Residual connection|residual connections]], [[Learned absolute position embeddings|learned absolute position embeddings]], and a 50,304-token vocabulary with a 2,048-token context, the input and output embeddings tied; the released weights hold 3,744,761,856 parameters in all, the Q-Former's 32 queries of width 768, the 39-block ViT-g image encoder of width 1408 and the OPT-2.7b decoder together.

```quote
We propose BLIP-2, a new vision-language pre-training method that bootstraps from frozen pre-trained unimodal models. [...] Q-Former consists of two transformer submodules that share the same self-attention layers: (1) an image transformer that interacts with the frozen image encoder for visual feature extraction, (2) a text transformer that can function as both a text encoder and a text decoder. [...] We initialize Q-Former with the pre-trained weights of BERT${}_{\text{base}}$ (Devlin et al., 2019), whereas the cross-attention layers are randomly initialized. In total, Q-Former contains 188M parameters. [...] In our experiments, we use 32 queries where each query has a dimension of 768 (same as the hidden dimension of the Q-Former).
```

## Remarks

- The entry is the released checkpoint `Salesforce/blip2-opt-2.7b`, the repository the hub names, whose language model is OPT-2.7b. The paper's Table 2 lists six variants, pairing the ViT-L/14 or ViT-g/14 image encoder with OPT-2.7b, OPT-6.7b, FlanT5-XL or FlanT5-XXL; the released weights are the ViT-g/14 with OPT-2.7b variant, whose 3,744,761,856 parameters the repository's record of its own safetensors files gives and the paper does not, the paper giving only the rounded 3.8 billion of Table 2 for "BLIP-2 ViT-g OPT 2.7B".
- The numbers of the architecture are read from the configuration file of the released weights, whose address `config` gives, and from the shapes of its safetensors files, since that file's `vision_config` and `qformer_config` are stubs that name no architecture. The configuration's `text_config` names 32 layers, a width of 2560, a feed-forward width of 10240, 32 attention heads and a vocabulary of 50,304; the safetensors header confirms 32 decoder layers with query, key, value and output projections of 2560 by 2560, a feed-forward of 10240 by 2560, an embedding of 50,304 by 2560 and a single tied output embedding, and the Q-Former's 32 queries of width 768 and its cross-attention from a width of 1408. The 2,048-token context is the `max_position_embeddings` of the OPT-2.7b configuration the released weights are built from, which the BLIP-2 configuration does not carry; the paper states no context length.
- The Size, Attention, Feed-forward and Residual-stream properties describe the OPT-2.7b decoder, the stack that writes the text and the one whose layers, width, heads and vocabulary are the meaningful numbers of the model; the image encoder and the Q-Former are separate stacks and are described here and not in those properties. The vision encoder is the ViT-g/14 of EVA-CLIP with its last layer removed, 39 blocks of width 1408 as the safetensors files show, and the Q-Former is a 12-layer BERT-base-scale encoder of width 768 with cross-attention layers; neither is a number the paper states beyond the Q-Former's 188M parameters and 32 queries of width 768.
- `token-mixer` is [[Multi-head attention]] of the OPT-2.7b decoder, every query head having its own key and value head, so `key-value-heads` equals `attention-heads` at 32 and `head-dimension` is the width over the heads, 80. The configuration names one head count and no key-value head count, and the safetensors files give full-width key, value and output projections, so there is no grouping or sharing. `positional-encoding` is the learned absolute position embedding of the OPT-2.7b decoder, which the safetensors files carry as `embed_positions` and the OPT configuration does not replace with a rotary one; the paper states no positional encoding for the decoder.
- `activation` is [[ReLU]], `norm-placement` is `pre` and `tied-embeddings` is yes, all from the OPT-2.7b configuration the released weights are built from, which sets `activation_function` to relu, `do_layer_norm_before` to true and ties the input and output embeddings; the safetensors files hold one embedding and no separate output projection. `qk-norm` is left empty: neither the configuration nor the paper states a normalization of the queries and the keys before their product.
- `optimizer` is [[AdamW]] and `schedule` is the [[Cosine decay|cosine schedule]], which Section 3.4 names: the AdamW optimizer with a weight decay of 0.05, a cosine learning-rate decay with a peak learning rate of 1e-4 and a linear warm-up of 2k steps, the minimum rate of the second stage being 5e-5. `batch-size` gives the image batch sizes of the two stages, 2320 for ViT-L and 1680 for ViT-g in the first stage and 1920 for OPT and 1520 for FlanT5 in the second, as Section 3.4 states them; the entry is the ViT-g variant, so the relevant first-stage batch is 1680 and the second-stage batch 1920. `precision` takes fp16: Section 3.4 converts the frozen ViT's and LLMs' parameters into FP16, except for FlanT5 where it uses BFloat16, and the released weights are float32 as the configuration's `torch_dtype` gives.
- `training-tokens` is left empty: the model is not a language model pretrained on a token corpus, and Section 3.4 gives the pre-training as 250k steps in the first stage and 80k in the second over 129 million images, not a token count. `data` names the 129 million images and their CapFilt captions, and that the image encoder and the language model are frozen and only the Q-Former is trained, as Section 3.4 states.
- `post-training` is left empty: the two stages of Section 3 are the pre-training of the Q-Former, and the paper describes no reinforcement learning from human feedback, no reward model and no training on human preferences. The paper does fine-tune BLIP-2 on individual tasks, which is not what this property records: for image captioning it keeps the LLM frozen and updates the Q-Former together with the image encoder on COCO with the language modeling loss (Section 4.2), for visual question answering it fine-tunes the Q-Former and the image encoder with an open-ended answer generation loss while keeping the LLM frozen (Section 4.3), and for image-text retrieval it fine-tunes the image encoder together with the Q-Former on COCO with the pre-training objectives and without the LLM (Section 4.4); the released checkpoint is not fine-tuned on any of these. `reasoning-mode` is none: neither the paper nor the model card describes any mode in which the model reasons at length before it answers. `distilled-from` is left empty: no part of the model is trained on the outputs of another model of the catalogue.
- `multi-token-prediction` is no: the OPT-2.7b decoder generates the answer autoregressively, one token at a time, as the language modeling loss of Section 3.3 trains it, and neither the paper nor the card states an objective that predicts more than the next token.
- The wiki holds no entry of the catalogue for the ViT-g/14 image encoder of EVA-CLIP, for the Querying Transformer, or for the fully-connected layer that projects the query embeddings into the width of OPT-2.7b, and none of the three can be named by a property; the paragraph and these remarks name them instead. This is a statement about the catalogue and not a claim of the paper, which names the encoder and the projection but gives neither an entry to point at.