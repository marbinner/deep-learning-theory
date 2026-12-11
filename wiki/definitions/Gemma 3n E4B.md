---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's open-weight multimodal model of June 2025, the larger of the two Gemma 3n sizes, which runs with the memory footprint of a 4-billion-parameter model."
axis: architecture
source: "[[gemma3nmodelcard]]"
locator: "Model card, Description"
# Release
developer: "Google DeepMind"
released: "2025-06"
open-weights: yes
license: "Gemma Terms of Use"
modalities: [text, image, audio, video]
config: https://huggingface.co/google/gemma-3n-E4B/raw/main/config.json
# Size
parameters: 7849978192
active-parameters:
layers: 35
width: 2048
ffn-width: 16384
head-dimension: 256
attention-heads: 8
key-value-heads: 2
vocabulary: 262400
context-length: 32768
tied-embeddings: yes
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "4 sliding : 1 full"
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
norm-placement:
connection:
# Pretraining
training-tokens: 1.1e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Web documents, code, mathematics, images and audio, in more than 140 languages; the knowledge cutoff is June 2024."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 3n E4B** is Google DeepMind's open-weight, natively multimodal language model of June 2025, the larger of the two Gemma 3n sizes and designed for execution on low-resource devices. It takes text, images, video and audio and generates text, and it has 7,849,978,192 parameters in all: a 35-block text transformer of width 2,048 with feed-forward blocks of width 16,384, eight query heads and two key and value heads of width 256, a vocabulary of 262,400 tokens and a context of 32,768 tokens. Twenty-eight of the 35 blocks restrict attention to a sliding window of 512 tokens and every fifth block attends over the whole context, with rotary position embeddings, RMS normalization and gated GELU feed-forward blocks. The name E4B refers to an effective size of about four billion parameters: the per-layer embedding matrices can be cached outside accelerator memory, so the model runs with the memory footprint of a 4-billion-parameter model although its raw count is eight billion, and the E4B model contains the smaller E2B model as a nested sub-model under the MatFormer design. It was pretrained on approximately 11 trillion tokens of web documents, code, mathematics, images and audio in more than 140 languages, with a knowledge cutoff of June 2024, and an instruction-tuned variant is released alongside it.

```quote
Gemma 3n models are designed for efficient execution on low-resource devices. They are capable of multimodal input, handling text, image, video, and audio input, and generating text outputs, with open weights for pre-trained and instruction-tuned variants. These models were trained with data in over 140 spoken languages. Gemma 3n models use selective parameter activation technology to reduce resource requirements. This technique allows the models to operate at an effective size of 2B and 4B parameters, which is lower than the total number of parameters they contain.
```

## Remarks

- The architectural numbers are those of the configuration of the released weights, read from the public mirror `unsloth/gemma-3n-E4B` because the repository `google/gemma-3n-E4B` is gated; `config` gives the official file, which could not be read. The mirror's `text_config` gives 35 layers, a hidden size of 2,048, an intermediate size of 16,384, a head dimension of 256, 8 attention heads, 2 key-value heads, a vocabulary of 262,400, a maximum of 32,768 positions, the 4-sliding-to-1-full layer pattern with a sliding window of 512, rotary base frequencies of 1,000,000 for full attention and 10,000 for sliding attention, an RMS-norm epsilon of 0.000001, and `gelu_pytorch_tanh` as the hidden activation. The configuration does not record whether the input and output embeddings are tied; `tied-embeddings` is `yes` because the released implementation `Gemma3nForConditionalGeneration` lists `lm_head.weight` in `_tied_weights_keys`, tying it to the input embedding.
- The 35 layers are the text transformer. The model also has a 12-block conformer audio encoder and a MobileNet-V5 vision encoder, and the `parameters` count is the total of the released safetensors; the model card rounds it to 8B.
- E4B is not a mixture of experts: every layer has a dense feed-forward block, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. The sources give the effective 4B as a memory footprint that the caching of the per-layer embeddings allows, not as a count of parameters that act on one token, so `active-parameters` is left empty too.
- The configuration sets `activation_sparsity_pattern` to 0.95 for the first ten blocks and 0 for the rest, and the released implementation drops gate activations below a threshold in those blocks. Neither the model card nor the developer guide [[gemma3ndeveloper]] explains it, and no property of the family records it.
- The model card and the developer guide [[gemma3ndeveloper]] do not state where the normalization stands relative to each sub-block, whether queries and keys are normalized before their product, or the form of the residual connection, so `norm-placement`, `qk-norm` and `connection` are left empty. They also give no optimizer, schedule, batch size or training precision, and no post-training recipe for the instruction-tuned variants, so those properties are left empty.
- The model card says "approximately 11 trillion tokens"; `training-tokens` gives 1.1e13. The developer guide [[gemma3ndeveloper]] reports the E4B model's LMArena score as above 1300, and describes KV cache sharing, AltUp and LAuReL as parts of the architecture, which no property of the family records.
