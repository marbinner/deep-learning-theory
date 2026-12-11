---
type: definition
kind: object
family: trained-model
summary: "OpenAI's open-weight 20.9-billion-parameter mixture-of-experts reasoning language model of August 2025."
axis: architecture
source: "[[openai2025gptoss]]"
locator: "The architecture, pretraining and post-training sections; Table 1"
# Release
developer: OpenAI
released: "2025-08-05"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/openai/gpt-oss-20b/raw/main/config.json
# Size
parameters: 2.091e10
active-parameters: 3.61e9
layers: 24
width: 2880
ffn-width: 2880
head-dimension: 64
attention-heads: 64
key-value-heads: 8
vocabulary: 201088
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "alternating sliding-window (128 tokens) and full attention"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 32
active-experts: 4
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
data: "A text-only dataset of trillions of tokens focused on STEM, coding and general knowledge, filtered for harmful content with the CBRN filters of GPT-4o; knowledge cutoff June 2024."
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**gpt-oss-20b** is OpenAI's open-weight, text-only autoregressive mixture-of-experts transformer language model, released in August 2025 under the Apache 2.0 licence, with 24 blocks, 20.9 billion parameters in all and 3.6 billion active parameters per token. Each block applies [[RMSNorm]] to the residual stream of width 2880 before its attention and mixture-of-experts sub-blocks, in the pre-normalization placement of GPT-2. A mixture-of-experts block holds 32 experts, and a linear router sends each token to its top 4, weighting their outputs by the softmax of the router scores over the selected experts only; the block uses a gated [[SwiGLU]] with clamping and a residual connection. Attention alternates between a banded window of 128 tokens ([[Sliding-window attention]]) and a fully dense pattern, with 64 query heads of dimension 64 and [[Grouped-query attention]] with 8 key and value heads; [[RoPE|rotary position embeddings]], extended by [[YaRN]], raise the context of the dense layers to 131,072 tokens. The model was post-trained with chain-of-thought reinforcement learning in the manner of OpenAI o3, which teaches it to reason and to use tools, and it supports three reasoning levels, low, medium and high, set in the system prompt.

```quote
The gpt-oss models are autoregressive Mixture-of-Experts (MoE) transformers [1, 2, 3, 4] that build upon the GPT-2 and GPT-3 architectures. We are releasing two model sizes: gpt-oss-120b, which consists of 36 layers (116.8B total parameters and 5.1B “active” parameters per token per forward pass), and gpt-oss-20b with 24 layers (20.9B total and 3.6B active parameters). [...] For both models, we select the top-$4$ experts for each token given by the router, and weight the output of each expert by the softmax of the router projection over only the selected experts. [...] Our SwiGLU implementation is unconventional, including clamping and a residual connection.. [...] Attention: Following GPT-3, attention blocks alternate between banded window and fully dense patterns [10][11], where the bandwidth is 128 tokens. Each layer has $64$ query heads of dimension $64$, and uses Grouped Query Attention (GQA [12][13]) with 8 key-value heads. We apply rotary position embeddings [14] and extend the context length of dense layers to $131{,}072$ tokens using YaRN [15].
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights. It agrees with the report on the depth, the width, the query and key-value heads, the vocabulary and the context length, and it gives the feed-forward width of 2880 and the untied input and output embeddings, which the report does not state: in a mixture-of-experts block the feed-forward width is the width of the hidden layer of one expert.
- Table 1 gives 20.91 billion parameters in all and 3.61 billion active parameters, and the text rounds them to 20.9 and 3.6 billion. The entry uses the table's numbers.
- The model card gives no number of pretraining tokens beyond "trillions", and no optimizer, learning-rate schedule, batch size or number format of pretraining, and it does not say whether the model predicts more than the next token, so those properties are left empty. The mixture-of-experts weights are quantized to MXFP4 in post-training, which the entry does not record as a training precision.
- The router is a linear projection followed by a top-4 selection and a softmax over the selected experts. The configuration file also sets an auxiliary router loss coefficient of 0.9, which the report does not describe. The wiki has no entry of the `routing` family for token-choice top-k routing, so `routing` is left empty.
- The report gives the post-training method as chain-of-thought reinforcement learning in the manner of OpenAI o3, and the wiki has no entry of the `rl-algorithm` family for it, so `post-training` is left empty.
- The report does not describe query-key normalization, so `qk-norm` is left empty; each head instead has a learned bias in the denominator of the softmax, in the manner of an attention sink.
- The abstract of the model card says that the models were trained with large-scale distillation, but the card does not name the model they were distilled from, so `distilled-from` is left empty.
- The model card is dated 5 August 2025, and the arXiv record lists the first version on 8 August 2025. The configuration file alternates 12 sliding-window layers with a window of 128 tokens and 12 fully dense layers, starting with a sliding-window layer.
