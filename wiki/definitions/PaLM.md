---
type: definition
kind: object
family: trained-model
summary: "Google Research's 540-billion-parameter dense decoder-only Transformer language model of 2022, trained on 780 billion tokens of text and code."
axis: architecture
source: "[[chowdhery2023palm]]"
locator: "Abstract; Sections 2, 3 and 5; Table 1"
# Release
developer: Google Research
released:
open-weights: false
license:
modalities: text
config:
# Size
parameters: 5.4035e11
active-parameters:
layers: 118
width: 18432
ffn-width: 73728
head-dimension: 256
attention-heads: 48
key-value-heads: 1
vocabulary: 256000
context-length: 2048
tied-embeddings: true
# Attention
token-mixer: "[[Multi-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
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
training-tokens: 7.8e11
optimizer: "[[Adafactor]]"
schedule: "[[Inverse square root schedule]]"
batch-size: "512 → 1024 → 2048 sequences (1M → 2M → 4M tokens)"
precision:
multi-token-prediction: false
data: "780 billion tokens of social media conversations (50%), filtered webpages (27%), books (13%), GitHub code (5%), Wikipedia (4%) and news (1%), about 22% of it non-English."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**PaLM** is Google Research's 540-billion-parameter language model of 2022: a dense, decoder-only Transformer trained on 780 billion tokens of text and code with the Pathways system on 6,144 TPU v4 chips across two pods ([[chowdhery2023palm]], Abstract, Sections 3 and 4). Every block has a feed-forward network that acts on every token, and the report takes the FLOPs per token to be about the number of parameters (Section 2.1, Table 1). The report lists its changes to the standard Transformer (Section 2): a [[SwiGLU]] activation in the feed-forward block; a "parallel" block, in which the attention and the feed-forward network both read the same normalized block input and each output is added to it, rather than the feed-forward network reading the output of the attention; [[Multi-query attention]], in which all 48 query heads share one key head and one value head; [[RoPE]] in place of absolute or relative position embeddings; input and output embeddings that share their weights; no bias in any dense kernel or layer norm; and a SentencePiece vocabulary of 256,000 tokens. Its 118 blocks are 18,432 wide, with 48 heads of dimension 256 and a feed-forward width of four times the model width, 73,728, and it was trained on sequences of 2,048 tokens with [[Adafactor]] at a learning rate of 0.01 held for the first 10,000 steps and then decayed as the inverse square root of the step, the batch size being raised from one to two to four million tokens (Sections 2.1 and 5). The report evaluates the pretrained model by few-shot prompting, and it names no release of the weights.

```quote
To further our understanding of the impact of scale on few-shot learning, we trained a $540$-billion parameter, densely activated, Transformer language model, which we call Pathways Language Model (PaLM).
```

## Remarks

- The report gives 540.35 billion parameters in Table 1 and "540 billion" in the abstract, so `parameters` carries the exact number of Table 1. The report publishes no configuration file, so `config` is left empty.
- The model has no mixture of experts: every block has a dense feed-forward network that acts on every token (Section 2.1). `active-parameters` is left empty because the report gives no separate count, and `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty for the same reason.
- Table 1's caption gives the feed-forward width as four times the model width and the attention head size as 256, which give 73,728 and 256 for the 540B model. The report gives one key and one value head shared by all query heads, which is multi-query attention (Section 2), so `key-value-heads` is 1.
- The report says the vocabulary has "256k tokens" and no more precise count, and `vocabulary` carries 256,000.
- The 2,048-token sequence length is the length the models were trained on (Section 5); the report states no longer context for the model.
- The normalization is layer normalization applied to the block input before both the attention and the feed-forward network, which is the parallel formulation the report gives (Section 2), so `norm-placement` is `pre`. The report does not say whether queries and keys are normalized, so `qk-norm` is left empty.
- The report does not state the numerical precision of pretraining, so `precision` is left empty. It trains without dropout (Section 5).
- The learning rate is held at 0.01 for the first 10,000 steps and then decayed as the inverse square root of the step number, and the report states no warmup (Section 5); `schedule` names [[Inverse square root schedule]], the planned entry of the family for that decay.
- The model card says the model is designed for research (Appendix E), and the report names no release of the weights, so `released` and `license` are left empty and `open-weights` is `false`.
- PaLM is evaluated as pretrained, by prompting (Section 6). The report also fine-tunes copies on SuperGLUE (Section 6.1.2) and on code, which it calls PaLM-Coder (Section 6.4); these are separate models, and the report describes no instruction tuning or reinforcement learning from human feedback, so `post-training`, `reasoning-mode` and `distilled-from` are left empty.
- The model is trained on the standard language-modelling loss, the average log probability of all tokens (Section 5), so it predicts the next token only and `multi-token-prediction` is `false`.
