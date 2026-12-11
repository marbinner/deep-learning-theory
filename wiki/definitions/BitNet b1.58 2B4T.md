---
type: definition
kind: object
family: trained-model
summary: "Microsoft Research's open-weight 2-billion-parameter language model, released on Hugging Face as microsoft/bitnet-b1.58-2B-4T, trained from scratch with ternary weights and 8-bit activations on 4 trillion tokens."
axis: architecture
source: "[[ma2025bitnet]]"
locator: "Abstract"
# Release
developer: Microsoft Research
released: "2025-04"
open-weights: true
license: MIT
modalities: [text]
config: https://huggingface.co/microsoft/bitnet-b1.58-2B-4T/raw/main/config.json
# Size
parameters: 2e9
active-parameters:
layers: 30
width: 2560
ffn-width: 6912
head-dimension:
attention-heads: 20
key-value-heads: 5
vocabulary: 128256
context-length: 4096
tied-embeddings: true
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[Squared ReLU]]"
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
training-tokens: 4e12
optimizer:
schedule: "[[Cosine decay]]"
batch-size:
precision:
multi-token-prediction:
data: "Publicly available text and code datasets, including DCLM and FineWeb-EDU, and synthetically generated mathematical data."
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**BitNet b1.58 2B4T** is Microsoft Research's open-weight language model of two billion parameters, whose linear layers are BitLinear layers: their weights are quantized during the forward pass to the ternary values $\{-1, 0, +1\}$ and their activations to 8-bit integers, so that a weight is stored in 1.58 bits. It was trained from scratch, not quantized after training, on four trillion tokens, and then fine-tuned for instruction following and aligned with direct preference optimization. Its feed-forward blocks use squared ReLU, its attention uses rotary position embeddings, and its normalization is subln; the published configuration gives 30 layers of width 2560, feed-forward width 6912, 20 query heads and 5 key and value heads, a vocabulary of 128,256 tokens and a context length of 4096.

```quote
We introduce BitNet b1.58 2B4T, the first open-source, native 1-bit Large Language Model (LLM) at the 2-billion parameter scale. Trained on a corpus of 4 trillion tokens, the model has been rigorously evaluated across benchmarks covering language understanding, mathematical reasoning, coding proficiency, and conversational ability. Our results demonstrate that BitNet b1.58 2B4T achieves performance on par with leading open-weight, full-precision LLMs of similar size, while offering significant advantages in computational efficiency, including substantially reduced memory footprint, energy consumption, and decoding latency. To facilitate further research and adoption, the model weights are released via Hugging Face along with open-source inference implementations for both GPU and CPU architectures.
```

## Remarks

- The report gives the parameter count only as 2 billion and describes the architecture in prose; the layer count, widths, head counts, vocabulary and context length above are read from the published `config.json` of the released weights, whose keys are `num_hidden_layers`, `hidden_size`, `intermediate_size`, `num_attention_heads`, `num_key_value_heads`, `vocab_size`, `max_position_embeddings` and `tie_word_embeddings`. Where the report and the configuration differ, the configuration describes the released weights.
- The report calls the normalization subln. The wiki has no entry for subln, so the `normalization` property is left empty.
- The report's second training stage is supervised fine-tuning, which the body names. The wiki has no entry for it that the `post-training` property can take, so the property names only direct preference optimization.
- The report does not name the optimizer, the batch size or the training precision, so those properties are left empty.
- The report describes the tokenizer as the LLaMA 3 byte-level byte-pair encoding with a vocabulary of 128,256 tokens (Section 2). The model card of the released weights describes the model as text generation in English, gives the context length of 4096 tokens and states the MIT licence.