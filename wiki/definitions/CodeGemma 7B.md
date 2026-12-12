---
type: definition
kind: object
family: trained-model
summary: "Google's 7-billion-parameter open code model of April 2024, on Hugging Face as google/codegemma-7b."
axis: architecture
source: "[[codegemma2024code]]"
locator: "Section 1; Section 2.1; Section 2.2"
# Release
developer: Google
released: "2024-04-09"
open-weights: yes
license: Gemma
modalities: [text, code]
config: https://huggingface.co/google/codegemma-7b/raw/main/config.json
# Size
parameters: 8537680896
active-parameters:
layers: 28
width: 3072
ffn-width: 24576
head-dimension: 256
attention-heads: 16
key-value-heads: 16
vocabulary: 256000
context-length: 8192
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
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
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "500 billion tokens of primarily English language data from web documents, mathematics and code, with an 80% code, 20% natural language mixture"
# Post-training
post-training:
reasoning-mode:
distilled-from:
built-from: "[[Gemma 7B]]"
review: draft
---

**CodeGemma 7B** is Google's open-weight, 7-billion-parameter decoder-only Transformer code model, released on 9 April 2024 as the pretrained 7B member of the CodeGemma collection, whose other pretrained member is the 2B model. It continues the pretrained [[Gemma 7B]] model on 500 billion tokens of primarily English data from web documents, mathematics and code, with an 80% code, 20% natural language mixture, and it is trained for fill-in-the-middle code completion. The CodeGemma report says only that it uses the same architecture as the Gemma family; the Gemma report gives 28 blocks of [[Multi-head attention]] with 16 query heads and 16 key and value heads, feed-forward blocks with the [[GeGLU]] activation, [[RMSNorm]] before each sub-layer, [[RoPE|rotary position embeddings]] in every layer and shared input and output embeddings ([[gemma2024gemma]], Section 2).

```quote
We present CodeGemma, a collection of open code models based on Google DeepMind’s Gemma models (Gemma Team et al., 2024). [...] Continuing from Gemma pretrained models, CodeGemma models are further trained on more than 500 to 1000 billion tokens of primarily code, using the same architectures as the Gemma model family. [...] We release a 7B code pretrained model and a 7B instruction-tuned code model. [...] All CodeGemma v1.0 models are further trained on 500 billion tokens of primarily English language data from web documents, mathematics, and code. [...] All 2B models are trained with 100% code while the 7B models are trained with a 80% code-20% natural language mixture. [...] The pretrained CodeGemma models are trained using a method based on the fill-in-the-middle (FIM) task (Bavarian et al., 2022) [...] The FIM rate is at 80% in most models, except the pretrained 2B v1.1 where it is at 90%.
```

## Remarks

- The report gives no architectural numbers of its own and says only that CodeGemma uses the same architectures as the Gemma family. The numbers in the entry are those of the configuration file of the released weights: `num_hidden_layers` 28, `hidden_size` 3072, `intermediate_size` 24576, `head_dim` 256, `num_attention_heads` 16, `num_key_value_heads` 16, `vocab_size` 256000 and `max_position_embeddings` 8192. The repository `google/codegemma-7b` is gated, and the file at the address in `config` was read in the ungated copy `unsloth/codegemma-7b`, whose architecture keys agree with the Gemma 7B configuration.
- `parameters` is the safetensors parameter count of the released checkpoint, 8,537,680,896, as the model repository reports it. The report calls the model a 7-billion-parameter model. The count is 393,216 smaller than the 8,538,074,112 of the Gemma 7B report's Table 2, which is 128 rows of width 3,072: the released configuration has a vocabulary of 256,000 rather than the report's 256,128.
- The CodeGemma report gives only the 500 billion tokens of continued pretraining added to the pretrained Gemma model (Section 2.1); the Gemma report gives 6T tokens for Gemma 7B ([[gemma2024gemma]], Section 4.1), but neither states a total for CodeGemma 7B, so `training-tokens` is left empty rather than set to the sum 6.5e12. The report also gives no optimizer, learning-rate schedule, batch size or numerical precision for this stage, so those properties are left empty.
- The entry is the pretrained checkpoint `google/codegemma-7b`. The report's Section 3 describes the instruction-tuned variant, so `post-training` is empty here. The report gives no query-key normalization, and every layer has full multi-head attention, so `qk-norm` and `layer-pattern` are left empty.
- The report gives the release date of the first collection, 9 April 2024, in which the 7B pretrained model appeared. `license` is the `gemma` licence of the [model card](https://huggingface.co/google/codegemma-7b).
