---
type: definition
kind: object
family: trained-model
summary: "Google's open-weight vision-language model of 2024 that reads an image and a task prefix and writes text back, the 3-billion checkpoint on Hugging Face as google/paligemma-3b-pt-224."
axis: architecture
source: "[[beyer2024paligemma]]"
locator: "Abstract; Sections 3.1, 3.2, 3.2.2, 3.2.3, 3.2.4, 3.2.5, 3.2.6, 5.3 and 7"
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

**PaliGemma 3B** is Google's open-weight vision-language model of 2024, the 3-billion checkpoint of the PaliGemma family on Hugging Face under the repository `google/paligemma-3b-pt-224`: one network that reads one or more images and a text description of the task, the prefix, and writes a text answer, the suffix, back, of under 3 billion parameters. It is a base model meant to be transferred rather than used as it stands: each task is named by its prefix before the question or the caption, the whole model is pretrained on a mixture of multimodal tasks with nothing frozen, and the report's Stage 3 fine-tunes every parameter on one task, or on a mixture of them for the "mix" checkpoint, which the report calls not instruction tuning but a step in that direction. It is built from three parts, the SigLIP ViT-So400m image encoder and the Gemma-2B decoder taken as released checkpoints, and a linear layer, zero-initialized, that carries the 256 image tokens of a $224\times 224$ image into the width of Gemma's token embeddings, so that the two sequences can be concatenated; the decoder sees the image and the prefix under full unmasked attention and the answer it writes under an autoregressive mask. The released weights hold 2,923,466,480 parameters, a count the repository's record of its own safetensors files gives and the report does not, which says only that the model is a sub-3 B VLM; the 18 blocks of the decoder are those of [[Gemma 2B|Gemma 2B]] as its configuration names them: width 2048, [[Multi-query attention]] with 8 query heads and a single key and value head, feed-forward blocks of width 16384 with the approximated [[GeGLU]] activation, [[RMSNorm]] before every sub-layer on top of the [[Residual connection|residual connections]], [[RoPE]] for the positions, and one output layer that shares the weights of the input embedding, over a vocabulary that the model extends by 1024 location tokens for binned normalized image coordinates and 128 codewords of a referring-expression segmentation VQ-VAE, to 257,152. Its pretraining sees slightly less than 350 billion tokens at 224 pixels and about 90 billion more over the two higher resolutions, with the parameters and the optimizer state kept in float32 and the learning rate on one continuous rsqrt curve over all the stages, which the report chains without decaying it between them and gives a slow linear warm-up for the image encoder.

```quote
PaliGemma is an open Vision-Language Model (VLM) that is based on the SigLIP-So400m vision encoder and the Gemma-2B language model. [...] It is trained to be a versatile and broadly knowledgeable base model that is effective to transfer. [...] PaliGemma consists of three components: [...] An image encoder, for which we use a publicly available SigLIP [siglip] checkpoint, specifically the “shape optimized” [5] ViT-So400m image encoder. [...] A decoder-only language model, for which we use the publicly available Gemma-2B v1.0 [82] raw pretrained checkpoint [...] A linear layer projecting SigLIP’s output tokens into the same dimensions as Gemma-2B’s vocab tokens, so they can be concatenated. [...] We always resize the image to a fixed square size (224, 448, or 896 pixels). This leads to a fixed number of image tokens per model variant (respectively 256, 1024, or 4096 tokens) [...] In order to maximize model capacity for such a small model, we have full (unmasked) attention on the whole input, i.e. the image and prefix tokens. [...] The suffix is our output and necessarily covered by an auto-regressive mask, including the PAD tokens. [...] Stage1 sees slightly less than 350 B tokens, and both Stage2 combined about 90 B tokens.
```

## Remarks

- The entry is the pretrained checkpoint of 224-pixel images, the repository `google/paligemma-3b-pt-224` that the hub and the plan name; the report trains two further checkpoints at 448 and 896 pixels by continuing the first, at a higher number of image tokens, at a text length of 512 tokens instead of 128, and with more weight on the tasks that need a higher resolution or a longer answer, the mixture's makeup staying the full set of tasks and only its weighting changing. The "mix" checkpoints are Stage 3 transfers of them to a mixture of tasks and have no entry of their own.
- The numbers of the architecture are read from the configuration file of the released weights, whose address `config` gives. That file is gated: the repository answers an anonymous reader that access is restricted and asks for a licence acceptance, so the file was read in the ungated copy that the repository `leo009/paligemma-3b-pt-224` carries, whose `text_config` names 18 layers, a width of 2048, a feed-forward width of 16384, 8 query heads, a single key and value head and a vocabulary of 257,216, and whose `vision_config` names the SigLIP encoder of 27 layers of width 1152 with 14-pixel patches; it names no head dimension, and the 256 of the entry follows from the width over the query heads, as the converters of the release write it. Every number the two sources agree on is the same in both; the one on which they differ, the vocabulary, is under the next point. The index of the mirror's safetensors files lists the 27-layer vision tower, the 18-layer decoder, one shared input-embedding and output-layer weight and the linear projector, so the released weights hold what the report describes.
- The vocabulary is 257,152: the report's Section 5.3 adds 1024 location tokens for binned normalized image coordinates and 128 VQ-VAE tokenized mask tokens to Gemma's vocabulary of 256,000 tokens, as recorded by the [[Gemma 2B]] entry, and the sum is 257,152. The released tokenizer confirms it: its vocabulary holds 257,152 entries with the largest id 257,151, of which exactly 1024 are the location tokens at ids 256,000–257,023 and exactly 128 are the mask tokens at ids 257,024–257,151. The count of the copy of the configuration that this entry read, 257,216, is 64 more than that sum, and the 64 are the padding the `transformers` converter of the release writes onto the embedding matrix (`pad_shape = 64`, for the performance of the matrix multiply): it resizes to the vocabulary's 257,152 plus the image token, and pads the rows up to a multiple of 64, which gives 257,216; the entry gives the sum the two sources state.
- `parameters` is the count of the safetensors of the released weights, which the repository's own record gives as 2,923,466,480 parameters in float32; the model card says "a total of 3 billion params" and the report calls the model a "sub-3 B VLM"; `active-parameters` is left empty, the model being dense.
- The release is 2024-05-14: Google's "Gemma releases" page lists "Release of PaliGemma" under May 14, 2024, the Hugging Face repository `google/paligemma-3b-pt-224` was created on 2024-05-12 and its first public capture is of 2024-05-14, as the [[PaliGemma]] entry records from the same sources. The report itself first appeared on arXiv on 2024-07-10. `open-weights` is yes with the licence `gemma` the repository's card gives, and the download is gated behind a licence acceptance the repository answers `gated: manual`.
- `head-dimension` 256, `attention-heads` 8 and `key-value-heads` 1 are the decoder's, and none of the three is a number the report states: it names its language model only as "the publicly available Gemma-2B v1.0 raw pretrained checkpoint". The configuration this entry read gives the 8 query heads and the single key and value head but names no head dimension; the 256 is the `head_dim` the transformers converter of the release writes for every variant, and it is also the width of 2048 over the 8 query heads, and the single key and value head makes every layer [[Multi-query attention]], as the [[Gemma 2B]] entry records for the decoder that PaliGemma is initialized from. `layers` 18, `width` 2048, `ffn-width` 16384 and `tied-embeddings` are the decoder's as well; the 18 layers, the width and the single key and value head are the decoder the report names as its initialization, and the tie the [[Gemma 2B]] entry records for it; the entry does not count the 27 layers of the SigLIP encoder, which is a separate stack of blocks and not part of the residual stream of the model.
- `context-length` is not a number the report gives: it states the sequence lengths of its stages, a text length of 128 tokens at 224 pixels and of 512 at the two higher resolutions, and no context of PaliGemma beyond them, and the copy of the configuration that this entry read names no maximum position either. The 8192 is therefore the context of the `google/gemma-2b` decoder that PaliGemma is initialized from, as the [[Gemma 2B]] entry gives it, and the entry records it as the decoder's context and not as a length the report measured PaliGemma at.
- `positional-encoding` is [[RoPE]] of the decoder, which the report's Section 7 names when it says that interpolating the rotary position indices of the image tokens for Stage 2 gave no benefit; the entry gives the decoder's, and says nothing of the SigLIP encoder, for which the wiki holds no entry.
- `qk-norm` is left empty: neither the report nor the configuration states a normalization of the queries and the keys before their product. The mixture-of-experts properties are left empty: the model is dense, every one of the 18 layers having one feed-forward block of width 16384.
- `optimizer` is left empty. The report states no optimizer for pretraining: it says that the data, the parameters and the optimizer state are partitioned across the devices and that the model parameters and the optimizer state are kept in float32, and Section 3.2.6 names no rule that turns gradients into updates. `precision` takes fp32 from that sentence, which the model card repeats for the released weights; the report gives no batch size for pretraining, and the only batch sizes it states are the transfer ones, `bs=256` for the ablation of Section 6.2 and 256, 128 or 64 per task in Appendix J, none of which is a property of pretraining.
- `schedule` is the [[Inverse square root schedule|inverse square root schedule]], which the report does not name so: it says that pretraining uses an "infinite" learning-rate schedule following ScalingViT, that this chains several stages without decaying the learning rate between them, and that pretraining "is one continuous rsqrt curve for all stages", and it gives the image encoder's learning rate a slow linear warm-up, which is the warm-up step of the schedule. The report states no formula, no warm-up length, no peak rate and no model width for the encoder's rate, so the entry names the family of the schedule and none of its values. For the transfer and not for pretraining the report recommends a cosine schedule with a short linear warm-up decaying to zero, the transfer acting as a cooldown.
- `training-tokens` is the sum of what Section 3.2.6 states: slightly less than 350 billion tokens in Stage 1 and about 90 billion over the two Stage 2 runs, so about 440 billion in all. The report gives these as the tokens of the stages and no total, and the number is the entry's sum of the two.
- `data` names the pretraining mixture and its stages: the two unimodal components are used as released, nothing is frozen in Stage 1, and Stage 2 continues on the same mixture with more weight on the tasks that need a higher resolution or a longer answer. The report gives no total size of the mixture; the model card names WebLI, CC3M-35L, VQ2A and VQG-CC3M-35L, OpenImages and WIT, and the report's Section 3.2.6 notes that some of the pretraining datasets remain private.
- `post-training` is left empty: the report's Stage 3 is the fine-tuning of the base model on one task or on a mixture of them, and the report says that this is not instruction tuning but a step in that direction. Supervised fine-tuning on data is not an entry of the families `rl-algorithm` or `loss` that the property takes, which is a fact about the catalogue and not a claim of the report; the [[Alpaca 7B]] and [[Janus-Pro]] entries leave the property empty for the same reason. `reasoning-mode` is none: neither the report nor the card describes any mode in which the model reasons at length before it answers, and the card says the model "is not a multi-turn chatbot" and is designed for a single round of image and text input. `distilled-from` is left empty: no part of the model is trained on the outputs of another model of the catalogue, the report's Stage 3 being training on data, and the report notes that none of its pretraining tasks is the output of a larger commercial VLM.
- `multi-token-prediction` is no: the decoder generates the answer autoregressively, one token at a time, and the report applies the next-token-prediction loss on the suffix only; neither the report nor the card states an objective that predicts more than the next token.
- The wiki holds no entry of the catalogue for the SigLIP-So400m image encoder as a component of this model, for the linear layer that projects its tokens into the width of the decoder, or for the referring-expression segmentation VQ-VAE whose codewords extend the vocabulary, and none of the three can be named by a property; the paragraph and these remarks name them instead. The encoder checkpoint itself has a planned entry, [[SigLIP So400m]], but as a trained model in its own right, at 384 pixels, and not as the component this model carries at 224 pixels.
