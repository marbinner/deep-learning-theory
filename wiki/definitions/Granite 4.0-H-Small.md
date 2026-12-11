---
type: definition
kind: object
family: trained-model
summary: "IBM's 32-billion-parameter open-weight mixture-of-experts language model of October 2025, with 36 Mamba-2 layers, 4 attention layers and 9 billion parameters active on one token."
axis: architecture
source: "[[Granite 4.0 H-Small base model card]]"
locator: "Model Summary; Model Architecture"
# Release
developer: IBM
released: "2025-10-02"
open-weights: yes
license: Apache 2.0
modalities: text
config: https://huggingface.co/ibm-granite/granite-4.0-h-small/raw/main/config.json
# Size
parameters: 32207337984
active-parameters: 9.0e9
layers: 40
width: 4096
ffn-width: 768
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 100352
context-length: 131072
tied-embeddings: yes
# Attention
token-mixer: ["[[Mamba-2]]", "[[Grouped-query attention]]"]
layer-pattern: "4 attention : 36 Mamba-2"
positional-encoding: "[[NoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 72
active-experts: 10
shared-experts: 2
routing:
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 2.25e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A mix of open source and proprietary data: DataComp-LM, GneissWeb, TxT360 subsets, Wikipedia and other enterprise-relevant sources."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Granite 4.0-H-Small** is IBM's 32-billion-parameter open-weight mixture-of-experts language model of October 2025, in which 9 billion parameters act on one token. Its 40 blocks are 36 [[Mamba-2]] state-space layers and 4 [[Grouped-query attention|grouped-query attention]] layers, in the 9:1 ratio that IBM describes in its announcement ([[IBM Granite 4.0 announcement]]), and the output of each block passes to a mixture of 72 experts of hidden size 768, of which 10 act on a token, beside two shared experts that are always activated ([[IBM Granite 4.0 announcement]]; the number of shared experts is in [[Granite 4.0 H-Small model disclosure]]). The feed-forward blocks use [[SwiGLU]], the blocks are normalized with [[RMSNorm]], the input and output embeddings are shared, and no positional encoding is used ([[NoPE]]). It was pretrained from scratch on approximately 23 trillion tokens in four stages, on a corpus drawn from DataComp-LM, GneissWeb, TxT360 subsets, Wikipedia and other enterprise sources ([[Granite 4.0 H-Small base model card]]; [[IBM Granite 4.0 announcement]]), and then finetuned into an instruct model by supervised finetuning, alignment with reinforcement learning and model merging ([[Granite 4.0 H-Small instruct model card]]).

```quote
Granite-4.0-H-Small-Base is a decoder-only, long-context language model designed for a wide range of text-to-text generation tasks. [...] The model is trained from scratch on approximately 23 trillion tokens following a four-stage training strategy: 15 trillion tokens in the first stage, 5 trillion in the second, 2 trillion in the third, and 0.5 trillion in the final stage. [...] Granite-4.0-H-Small-Base is based on a decoder-only MoE transformer architecture. Core components of this architecture are: GQA, Mamba2, MoEs with shared experts, SwiGLU activation, RMSNorm, and shared input/output embeddings.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which agrees with the table of the model card: 40 layers, of which the four at positions 6, 16, 26 and 36 are attention layers and the other 36 Mamba-2; a hidden size of 4096; 32 attention heads of dimension 128 and 8 key and value heads; 72 routed experts of intermediate size 768 with 10 active; two shared experts of intermediate size 1536; a vocabulary of 100,352 tokens; a longest position of 131,072; tied input and output embeddings; and `position_embedding_type` `nope`. The configuration also gives the Mamba-2 state size of 128 and 128 Mamba-2 heads.
- IBM's disclosure gives the exact parameter count, 32,207,337,984, and two shared experts of hidden size 1536, where the model card gives 32 billion and the singular "Shared expert hidden size".
- The model card says approximately 23 trillion training tokens and its four stages give 15, 5, 2 and 0.5 trillion, which sum to 22.5 trillion; IBM's announcement describes a 22-trillion-token corpus. The entry gives the sum of the stages.
- The model disclosure records the release date as 10/05/2025, that is October 5th in the month/day order of the file's other dates, while the model card and IBM's announcement give October 2nd, 2025, and the entry gives that.
- The model card gives the layer counts as "4 attention / 36 Mamba2", and IBM's announcement gives the same split as a 9:1 ratio of Mamba-2 layers to transformer blocks.
- IBM's announcement says the models were trained on samples of up to 512K tokens and that performance was validated up to 128K; the configuration's longest position is 131,072, and the entry gives that.
- The sources do not disclose the optimizer, the batch size, the precision of training, where the normalization stands in a block, the residual connection or the routing of tokens to experts. They give the learning-rate schedule only stage by stage, as a power scheduler in the first two stages, an exponential decay in the third and a linear decay to zero in the fourth, and the entry names no schedule entry for it.
- The configuration also holds Granite-specific scalings: an embedding multiplier of 12, an attention multiplier of 1/128, a residual multiplier of 0.22 and a logits scaling of 16.
- The model card of the instruct model states that its post-training combines supervised finetuning, model alignment using reinforcement learning and model merging, but names no algorithm of the wiki's catalogue for either.
