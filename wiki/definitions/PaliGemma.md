---
type: definition
kind: object
family: trained-model
summary: "Google's open-weight vision-language model of 2024 that reads an image and a task prefix and writes text back, built on the SigLIP-So400m encoder and the Gemma-2B decoder, 2,923,466,480 parameters."
axis: architecture
source: "[[beyer2024paligemma]]"
locator: "Sections 3.1, 3.2, 3.2.6 and 5.3; Abstract"
# Release
developer: Google
released: "2024-05-14"
open-weights: yes
license: "Gemma"
modalities: [image, text]
config: https://huggingface.co/google/paligemma-3b-pt-224/raw/main/config.json
# Size
parameters: 2923466480
active-parameters:
layers: 18
width: 2048
ffn-width: 16384
head-dimension: 256
attention-heads: 8
key-value-heads: 1
vocabulary: 257152
context-length: 8192
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-query attention]]"
layer-pattern: "Multi-query attention in all 18 layers"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 4.4e11
optimizer:
schedule: "[[Inverse square root schedule]]"
batch-size:
precision: [fp32]
multi-token-prediction: no
data: "The SigLIP-So400m image encoder and the Gemma-2B decoder as released; then one billion multimodal examples at 224 pixels and a text length of 128 tokens over a mixture of captioning in over 100 languages, OCR, generated visual question answering and visual question generation, open-world detection and instance segmentation and grounded captioning, on WebLI, CC3M-35L translated into 35 languages, VQ2A and VQG-CC3M-35L, OpenImages and WIT, the whole model trained and nothing frozen; continued for 50 million examples at 448 pixels and 10 million at 896 pixels with a text length of 512"
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**PaliGemma** is Google's open-weight vision-language model, one network that reads one or more images and a text prompt and writes a text answer back, of under 3 billion parameters, the 3-billion checkpoint being the repository `google/paligemma-3b-pt-224` on Hugging Face. What is particular about it is that it is a base model meant to be transferred rather than used as it stands: each task is named by a task prefix before the question or the caption, the whole model is pretrained on multimodal tasks with nothing frozen, and the report's Stage 3 fine-tunes every parameter on one task, or on a mixture of them for the "mix" checkpoint. It is built from three parts, the SigLIP ViT-So400m image encoder and the Gemma-2B decoder taken as released checkpoints, and a linear layer, zero-initialized, that carries the 256 image tokens of a $224\times 224$ image into the width of Gemma's token embeddings, so that the two sequences can be concatenated; the decoder sees the image and the prefix under full unmasked attention and the answer it writes under an autoregressive mask. The released weights hold 2,923,466,480 parameters, a count the repository's record of its own safetensors files gives and the report does not, which says only that the model is a sub-3 B VLM; the 18 blocks of the decoder are those of [[Gemma 2B|Gemma 2B]] as its configuration names them: width 2048, [[Multi-query attention]] with 8 query heads and a single key and value head, feed-forward blocks of width 16384 with the approximated [[GeGLU]] activation, [[RMSNorm]] before every sub-layer on top of the [[Residual connection|residual connections]], [[RoPE]] for the positions, and one output layer that shares the weights of the input embedding, over a vocabulary that the model extends by 1024 location tokens for binned normalized image coordinates and 128 codewords of a referring-expression segmentation VQ-VAE, to 257,152. Its pretraining sees slightly less than 350 billion tokens at 224 pixels and about 90 billion more over the two higher resolutions, with the parameters and the optimizer state kept in float32 and the learning rate on one continuous rsqrt curve over all the stages, which the report chains without decaying it between them and gives a slow linear warm-up for the image encoder.

```quote
PaliGemma is an open Vision-Language Model (VLM) that is based on the SigLIP-So400m vision encoder and the Gemma-2B language model. [...] PaliGemma consists of three components: [...] An image encoder, for which we use a publicly available SigLIP [siglip] checkpoint, specifically the “shape optimized” ViT-So400m image encoder. [...] A decoder-only language model, for which we use the publicly available Gemma-2B v1.0 [82] raw pretrained checkpoint [...] A linear layer projecting SigLIP’s output tokens into the same dimensions as Gemma-2B’s vocab tokens, so they can be concatenated. [...] We always resize the image to a fixed square size (224, 448, or 896 pixels). This leads to a fixed number of image tokens per model variant (respectively 256, 1024, or 4096 tokens), which we place in the front [...] In order to maximize model capacity for such a small model, we have full (unmasked) attention on the whole input, i.e. the image and prefix tokens. [...] The suffix is our output and necessarily covered by an auto-regressive mask, including the PAD tokens. [...] Stage1 sees slightly less than 350 B tokens, and both Stage2 combined about 90 B tokens. [...] Model parameters and optimizer state are kept in float32 to guarantee stable training
```

> [!notation]
> - $L_{\mathrm{img}}$ — the number of image tokens of one image, the number of its patches: 256 at 224 pixels, 1024 at 448 and 4096 at 896.

## Remarks

- The entry is the pretrained checkpoint of 224-pixel images, the repository `google/paligemma-3b-pt-224` that the model card of the family names; the report trains two further checkpoints at 448 and 896 pixels by continuing the first, at a higher number of image tokens $L_{\mathrm{img}}$, at a text length of 512 tokens instead of 128, and with more weight on the tasks that need a higher resolution or a longer answer, the mixture's makeup staying the full set of tasks and only its weighting changing. The "mix" checkpoints are Stage 3 transfers of them to a mixture of tasks and have no entry of their own.
- The numbers of the architecture are read from the configuration file of the released weights, whose address `config` gives. That file is gated: the repository answers an anonymous reader that access is restricted and asks for a licence acceptance, so the file was read in the ungated copy that the repository `leo009/paligemma-3b-pt-224` carries, whose `text_config` names 18 layers, a width of 2048, a feed-forward width of 16384, 8 query heads, a single key and value head and a vocabulary of 257,216, and whose `vision_config` names the SigLIP encoder of 27 layers of width 1152 with 14-pixel patches; it names no head dimension, and the 256 of the entry follows from the width over the query heads, as the converters of the release write it. Every number the two sources agree on is the same in both; the one on which they differ, the vocabulary, is under the next point.
- The vocabulary is 257,152: the `big_vision` README of the model says that PaliGemma uses the Gemma tokenizer of 256,000 tokens extended by 1024 entries for the coordinates in normalized image space and 128 entries for the codewords of the referring-expression segmentation VQ-VAE, and the report's Section 5.3 adds the same 1024 location tokens and the same 128 mask tokens. The count of the copy of the configuration that this entry read, 257,216, is 64 more than that sum, and no source states what those 64 are; the entry gives the sum the two sources state.
- `parameters` is the count of the safetensors of the released weights, which the repository reports as 2,923,466,480 parameters in float32; the model card says "a total of 3 billion params" and the report calls the model a "sub-3 B VLM"; `active-parameters` is left empty, the model being dense.
- The release is 2024-05-14: Google's "Gemma releases" page (ai.google.dev/gemma/docs/releases, as captured by the Internet Archive) lists "Initial release of PaliGemma" under May 14, 2024, the Hugging Face repository `google/paligemma-3b-pt-224` was created on 2024-05-12 and its first public capture is of 2024-05-14. The report itself first appeared on arXiv on 2024-07-10. `open-weights` is yes with the licence `gemma` the repository's card gives, and the download is gated behind a licence acceptance the repository answers `gated: manual`.
- `head-dimension` 256, `attention-heads` 8 and `key-value-heads` 1 are the decoder's, and none of the three is a number the report states: it names its language model only as "the publicly available Gemma-2B v1.0 raw pretrained checkpoint". The configuration this entry read gives the 8 query heads and the single key and value head but names no head dimension; the 256 is the `head_dim` the transformers converter of the release writes for every variant, and it is also the width of 2048 over the 8 query heads, so the 8 query heads give a query projection of 2048 columns over the width of 2048, and the single key and value head makes every layer [[Multi-query attention]], as the [[Gemma 2B]] entry records for the decoder that PaliGemma is initialized from. `layers` 18, `width` 2048, `ffn-width` 16384 and `tied-embeddings` are the decoder's as well; the 18 layers, the width and the single key and value head are the decoder the report names as its initialization, and the tie the [[Gemma 2B]] entry records for it; the entry does not count the 27 layers of the SigLIP encoder, which is a separate stack of blocks and not part of the residual stream of the model.
- `vocabulary` is the sum the `big_vision` README and the transformers converter of the release give, 256,000 tokens of the Gemma tokenizer plus the 1024 location entries and the 128 VQ-VAE codewords, so 257,152; the report adds the same 1024 and 128 tokens to Gemma's vocabulary and gives no total. The copy of the configuration of the released weights that this entry read names 257,216, 64 more, and no source states what those 64 are; the entry gives the sum the two sources state and says here that it is not the number the configuration names.
- `context-length` is not a number the report gives: it states the sequence lengths of its stages, `N_txt` 128 at 224 pixels and `N_txt` 512 at the two higher resolutions, and no context of PaliGemma beyond them, and the copy of the configuration that this entry read names no maximum position either. The 8192 is therefore the `max_position_embeddings` of the configuration of the `google/gemma-2b` decoder that PaliGemma is initialized from, as the [[Gemma 2B]] entry gives it, and the entry records it as the decoder's context and not as a length the report measured PaliGemma at.
- `positional-encoding` is [[RoPE]] of the decoder, which the report's Section 7 names when it says that interpolating the rotary position indices of the image tokens for Stage 2 gave no benefit; the entry gives the decoder's, and says nothing of the SigLIP encoder, for which the wiki holds no entry.
- `qk-norm` is left empty: neither the report nor the configuration states a normalization of the queries and the keys before their product. The mixture of experts properties are left empty and so is `dense-layers`: every one of the 18 layers has one dense feed-forward block of width 16384.
- `optimizer` is left empty. The report states no optimizer for pretraining: it says that the data, the parameters and the optimizer state are partitioned across the devices and that the model parameters and the optimizer state are kept in float32, and Section 3.2.6 names no rule that turns gradients into updates. `precision` takes fp32 from that sentence, which the model card repeats for the released weights; the report gives no batch size for pretraining, and the only one it states is the `bs=256` of the transfer ablation of Section 6.2, which is not a property of pretraining.
- `schedule` is the [[Inverse square root schedule|inverse square root schedule]], which is the only entry of the family whose decay is an inverse square root; the report does not name it so. It says that pretraining uses an "infinite" learning-rate schedule following ScalingViT, that this chains several stages without decaying the learning rate between them, and that pretraining "is one continuous rsqrt curve for all stages", and it gives the image encoder's learning rate a slow linear warm-up, which is the warm-up step of the schedule. The report states no formula, no warm-up length, no peak rate and no model width for the encoder's rate, so the entry names the family of the schedule and none of its values, and the formula of the linked entry is that entry's and not a number the report gives for PaliGemma. For the transfer and not for pretraining the report recommends a cosine schedule with a short linear warm-up decaying to zero, the transfer acting as a cooldown.
- `training-tokens` is the sum of what Section 3.2.6 states: slightly less than 350 billion tokens in Stage 1 and about 90 billion over the two Stage 2 runs, so about 440 billion in all. The report gives these as the tokens of the stages and no total, and the number is the entry's sum of the two.
- `data` names the pretraining mixture and its stages: the two unimodal components are used as released, nothing is frozen in Stage 1, and Stage 2 continues on the same mixture with more weight on the tasks that need a higher resolution or a longer answer. The report gives no total size of the mixture; the model card names WebLI, CC3M-35L, VQ2A and VQG-CC3M-35L, OpenImages and WIT, and the report's Section 3.2.6 notes that some of the pretraining datasets remain private.
- `post-training` is left empty: the report's Stage 3 is the fine-tuning of the base model on one task or on a mixture of them, and the report says that this is not instruction tuning but a step in that direction. Supervised fine-tuning on data is not an entry of the families `rl-algorithm` or `loss` that the property takes, which is a fact about the catalogue and not a claim of the report; the [[Alpaca 7B]] and [[Janus-Pro]] entries leave the property empty for the same reason. `reasoning-mode` is none: neither the report nor the card describes any mode in which the model reasons at length before it answers, and the card says the model "is not a multi-turn chatbot" and is designed for a single round of image and text input. `distilled-from` is left empty: no part of the model is trained on the outputs of another model of the catalogue, the report's Stage 3 being training on data.
- `multi-token-prediction` is no: the decoder generates the answer autoregressively, one token at a time, as the report's Section 3.1 says of the suffix, and neither the report nor the card states an objective that predicts more than the next token.
- The wiki holds no entry of the catalogue for the SigLIP-So400m image encoder, for the linear layer that projects its tokens into the width of the decoder, or for the referring-expression segmentation VQ-VAE whose codewords extend the vocabulary, and none of the three can be named by a property; the paragraph and these remarks name them instead. This is a statement about the catalogue and not a claim of the report, which names the encoder and the projection but gives neither an entry to point at; the [[DeepSeek-VL2]] and [[Janus-Pro]] entries say the same of the encoders and the tokenizers they have no entry for.
