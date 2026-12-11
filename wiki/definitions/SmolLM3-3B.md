---
type: definition
kind: object
family: trained-model
summary: "Hugging Face's 3-billion-parameter dense decoder-only language model of July 2025, trained on 11.2T tokens and released with open weights and a switchable reasoning mode."
axis: architecture
source: "[[smollm3report]]"
locator: "Architecture and training details; Data mixture and training stages; Post-training"
# Release
developer: Hugging Face
released: "2025-07-08"
open-weights: yes
license: Apache 2.0
modalities: text
config: https://huggingface.co/HuggingFaceTB/SmolLM3-3B/raw/main/config.json
# Size
parameters: 3075098624
active-parameters:
layers: 36
width: 2048
ffn-width: 11008
head-dimension:
attention-heads: 16
key-value-heads: 4
vocabulary: 128256
context-length: 65536
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: ["[[RoPE]]", "[[NoPE]]"]
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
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
training-tokens: 1.12e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "2.36M tokens"
precision: bf16
multi-token-prediction:
data: "A three-stage mixture of web text (FineWeb-Edu, DCLM, FineWeb2 and FineWeb2-HQ), code (The Stack v2, StarCoder2 pull requests, notebooks, GitHub issues and StackExchange) and mathematics (FineMath, InfiWebMath and MegaMath), with multilingual web text at 12% of the web portion."
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**SmolLM3-3B** is Hugging Face's dense decoder-only Transformer language model with 3,075,098,624 parameters, released with open weights under the Apache 2.0 licence. Its 36 blocks have a hidden size of 2048 and use [[Grouped-query attention]] with 16 query heads and 4 key and value heads, a feed-forward block of width 11008 with a [[SiLU]] activation and [[RMSNorm]]; the rotary position embedding is dropped from every fourth block, so three blocks of each four carry [[RoPE]] and the fourth carries none ([[NoPE]]), and the input and output embeddings are tied. It was pretrained on 11.2T tokens in three stages of web, code and mathematics data with the [[AdamW]] optimizer and the [[Warmup-stable-decay]] schedule, then trained for long context up to 64k tokens and for reasoning; supervised fine-tuning, alignment by Anchored Preference Optimization, a variant of direct preference optimization, and a linear merge of the aligned checkpoints with a mid-training checkpoint produced the released checkpoint, which answers in either a reasoning or a non-reasoning mode selected by the `/think` and `/no_think` flags of its chat template, and YaRN extrapolation extends its context to 128k tokens at inference.

```quote
SmolLM3 follows a transformer decoder architecture with tied embedding similar to SmolLM2, building on Llama architecture with some key modifications optimized for efficiency and long context performance. [...] We replaced multi-head attention with grouped-query attention using 4 groups. [...] We implemented NoPE from [...] selectively removing rotary position embeddings from every 4th layer. This approach improves long context performance without affecting short context capabilities, as confirmed by our ablations.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. The report gives the 3B scale, the four groups of the grouped-query attention and the removal of the rotary embedding from every fourth layer; it gives no depth, hidden size, feed-forward width, head count or vocabulary.
- The report and the model card round the parameter count to 3B; the entry gives 3,075,098,624, the total that the safetensors metadata of the released weights reports.
- The report says 11.2T pretraining tokens, although its third stage ends at 11.1T, and the model card says 11T; the entry takes the 11.2T of the report.
- The configuration sets `max_position_embeddings` to 65536 and no rotary scaling; the report trains on 64k tokens, and the model card says that YaRN extrapolates at inference to 128k tokens. The entry records the 65536 of the configuration in `context-length`.
- Every layer of the configuration's `layer_types` is a full-attention layer, so `layer-pattern` is left empty; the 3:1 alternation of the report is in the positional encoding, and the configuration's `no_rope_layers` marks the fourth layer of each group of four.
- The configuration names `silu` as the hidden activation, and the entry takes that activation. No source states that the feed-forward block is gated, so the entry does not name a gated unit.
- The only normalization setting of the configuration is `rms_norm_eps`, and the entry takes [[RMSNorm]] from it.
- No source states where the normalization stands relative to each block, whether queries and keys are normalized, the residual connections, or the head dimension, so `norm-placement`, `qk-norm`, `connection` and `head-dimension` are left empty.
- Post-training is supervised fine-tuning followed by Anchored Preference Optimization, a variant of direct preference optimization. Neither method has an entry in the `rl-algorithm` or `loss` families, so `post-training` is left empty and they are described here.
- The licence is the `license` field of the model card, Apache 2.0. `released` is the date of the report, 8 July 2025, which is also the day the repository of the released weights was created.
