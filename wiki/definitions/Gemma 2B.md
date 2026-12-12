---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 2-billion-parameter open-weight decoder-only language model of February 2024, the smaller first-generation Gemma, with multi-query attention and trained on 3T tokens."
axis: architecture
source: "[[gemma2024gemma]]"
locator: "Section 2, Table 1; Section 3, Table 2; Section 4.1"
# Release
developer: Google DeepMind
released: "2024-02-21"
open-weights: yes
license: Gemma
modalities: text
config: https://huggingface.co/google/gemma-2b/raw/main/config.json
# Size
parameters: 2506172416
active-parameters:
layers: 18
width: 2048
ffn-width: 16384
head-dimension: 256
attention-heads: 8
key-value-heads: 1
vocabulary: 256000
context-length: 8192
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-query attention]]"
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
training-tokens: 3e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Primarily-English web documents, mathematics and code"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 2B** is the 2-billion-parameter member of Google DeepMind's first-generation Gemma family of open-weight language models, a dense decoder-only Transformer released for CPU and on-device applications. It has 18 blocks of width 2048, each with [[Multi-query attention]]: 8 query heads and a single key and value head, all of width 256. Each block holds a feed-forward block whose two branches are of width 16384 with the approximated [[GeGLU]] activation, [[RMSNorm]] normalizes the input of every attention and feed-forward sub-layer, and positions are encoded by [[RoPE]] in each layer; the input embedding and the output layer share their weights, over a vocabulary of 256,000 tokens inherited from Gemini, and the model is made for a context of 8192 tokens. It is pretrained on 3 trillion tokens of primarily-English web documents, mathematics and code, and it is not multimodal.

```quote
The Gemma model architecture is based on the transformer decoder (Vaswani et al., 2017). The core parameters of the architecture are summarized in Table 1. Models are trained on a context length of 8192 tokens. [...] Notably, the 7B model uses multi-head attention while the 2B checkpoints use multi-query attention (with $num\_kv\_heads=1$), based on ablations that showed that multi-query attention works well at small scales (Shazeer, 2019). [...] Rather than using absolute positional embeddings, we use rotary positional embeddings in each layer; we also share embeddings across our inputs and outputs to reduce model size. [...] The standard ReLU non-linearity is replaced by the approximated version of the GeGLU activation function. [...] We normalize the input of each transformer sub-layer, the attention layer and the feedforward layer, with RMSNorm (Zhang and Sennrich, 2019) to stabilize the training. [...] Gemma 2B and 7B are trained on 3T and 6T tokens respectively of primarily-English data from web documents, mathematics, and code.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which the entry links to under `config`; the repository on Hugging Face is gated behind a licence acceptance, so the file was read from the ungated copy that the repository `unsloth/gemma-2b` carries. Its keys give `num_hidden_layers` 18, `hidden_size` 2048, `intermediate_size` 16384, `head_dim` 256, `num_attention_heads` 8, `num_key_value_heads` 1, `vocab_size` 256000, `max_position_embeddings` 8192, `rope_theta` 10000 and `hidden_act` "gelu". The `hidden_act` is the GELU gate of the approximated GeGLU that the report names.
- The configuration and Table 1 of the report agree on the feed-forward width: Table 1's 32768 is the two branches of 16384 together (2 × 16384 = 32768), and the configuration's `intermediate_size` of 16384 is the width of one branch. They differ on the vocabulary: Table 1 gives 256,128, the report's text says 256k, and the released weights hold 256,000; the entry follows the weights. The report says the vocabulary is inherited from the large Gemini vocabulary of 256k entries.
- Table 2 gives 524,550,144 embedding and 1,981,884,416 non-embedding parameters, 2,506,434,560 in all, with the 256,128-entry vocabulary of Table 1 (524,550,144 = 256,128 × 2,048). The released weights use the 256,000-entry vocabulary (524,288,000 = 256,000 × 2,048), and their count is 2,506,172,416, which the entry gives under `parameters`; the difference of 262,144 = 128 × 2,048 is the embedding matrix. The safetensors metadata of the copy in `unsloth/gemma-2b` reports 2,506,172,416 parameters in bfloat16, and every other parameter agrees between the two counts.
- The report gives the 2B model one key and value head and 8 query heads of size 256 in Table 1, and the configuration agrees; the layer is therefore [[Multi-query attention]], unlike the multi-head attention of [[Gemma 7B|the 7B model]].
- The report gives no pretraining optimizer, learning-rate schedule, batch size or training precision, and the entry leaves those properties out. Section 3 says only that the optimizer state is sharded with techniques similar to ZeRO-3 and that the 2B model was pretrained across 2 pods of 256 TPUv5e, 512 chips in all. The `torch_dtype` bfloat16 of the configuration copy is the type that copy is stored in, not a number format of training.
- The entry is the pretrained checkpoint `google/gemma-2b`. The instruction-tuned checkpoint `google/gemma-2b-it` is trained from it by supervised fine-tuning on English synthetic and human-written prompt-response pairs, followed by reinforcement learning from human feedback (Section 5), so `post-training` is empty for the base model.
- The model card of `google/gemma-2b` gives the licence as `gemma` and the inputs as text; the repository was created on 2024-02-08. `released` is 2024-02-21, the date of [Google's announcement](https://blog.google/innovation-and-ai/technology/developers-tools/gemma-open-models/) of the family. The card describes the family's data as 6 trillion tokens, while the report gives 3 trillion for the 2B model, and the entry follows the report.
- Neither the report nor the card states a query-key normalization, a reasoning mode, a distillation for the first-generation models, or that more than the next token is predicted, so `qk-norm`, `reasoning-mode`, `distilled-from` and `multi-token-prediction` are left empty. Every layer of the model uses the same token mixer, so `layer-pattern` is empty.
