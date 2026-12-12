---
type: definition
kind: object
family: trained-model
summary: "Microsoft's open-weight 42-billion-parameter mixture-of-experts language model of August 2024, with 16 experts of which 2 act on each token and 6.6 billion active parameters."
axis: architecture
source: "[[abdin2024phi]]"
locator: "Sections 2 and 4; the configuration and modelling file of the released weights; the model card (`microsoft2024phi`)"
# Release
developer: Microsoft
released: "2024-08"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/microsoft/Phi-3.5-MoE-instruct/raw/main/config.json
# Size
parameters: 4.2e10
active-parameters: 6.6e9
layers: 32
width: 4096
ffn-width: 6400
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 32064
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[LongRoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 16
active-experts: 2
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 4.9e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A corpus of 4.9 trillion tokens, 10% of them multilingual, of filtered public documents, synthetic textbook-like data and high-quality chat-format supervised data, as the model card of the released weights (`microsoft2024phi`) describes it."
# Post-training
post-training: ["[[Proximal policy optimization]]", "[[Direct preference optimization]]"]
reasoning-mode:
distilled-from:
review: draft
---

**Phi-3.5-MoE** is Microsoft's open-weight mixture-of-experts decoder-only language model of August 2024. Its 32 blocks have a width of 4096 and replace the feed-forward network with a mixture of 16 experts, each a separate gated linear unit of intermediate width 6400, and a top-2 router sends each token to 2 of them; the model has 42 billion parameters in all and 6.6 billion active for one token. Its attention is [[Grouped-query attention]] with 32 query heads of dimension 128 and 8 key-value heads, and the released configuration sets a context length of 131,072 tokens, reached from 4,096 by [[LongRoPE]], with a vocabulary of 32,064 tokens that the report gives as well. The released weights use [[Layer normalization (definition)|layer normalization]] before each sub-block and [[Residual connection|residual connections]]; the model card of the released weights (`microsoft2024phi`, https://huggingface.co/microsoft/Phi-3.5-MoE-instruct) gives the release date of August 2024, 4.9 trillion training tokens and post-training with supervised fine-tuning, [[Proximal policy optimization|proximal policy optimization]] and [[Direct preference optimization|direct preference optimization]], while the report gives two stages, supervised fine-tuning and direct preference optimization, for phi-3.

```quote
The phi-3.5-MoE adopts an Mixture-of-Experts (MoE) architecture to selectively activate parts of modules on specific inputs to improve the model efficiency. It incorporates MoE layer as its feedforward models, employing the top2 routing among 16 expert networks. Particularly, each expert network is a separate GLU network and the routing module will selectively activate 2 expert networks out of the 16 expert networks for each token, leaving 16×3.8B model to have 6.6B activated parameters with 42B total parameters. Additionally, we utilize the SparseMixer approach [LGC23, LDL+23] for training the sparse router in the MoE model. For comparison with other Phi series models, phi-3.5-MoE uses the same tokenizer as phi-3-medium and phi-3-mini with vocabulary size of 32064.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`. It gives 32 layers, a hidden size of 4096, 32 attention heads, 8 key and value heads, an intermediate size of 6400, a vocabulary of 32064 tokens and untied input and output embeddings; the head dimension of 128 is not in it but follows from the hidden size divided by the number of attention heads, and the report states the vocabulary too.
- The report gives the 16 experts, the top-2 routing, the GLU expert networks, the 6.6 billion active and 42 billion total parameters, the vocabulary of 32064 and the extension of the context from 4K to 128K by long-rope and a mixed context window. It does not give the depth, the width, the attention heads, the key and value heads or the width of an expert; those are the configuration's. The report rounds the context to 128K, which is the configuration's 131072 tokens.
- The report calls each expert a GLU network and the configuration gives `hidden_act: silu`; the entry links [[SwiGLU]], the gated linear unit with the SiLU gate.
- The released modelling file places a layer normalization before the attention module and another before the mixture of experts in every block, and adds the residual connection after each; it instantiates `nn.LayerNorm` with `rms_norm_eps`, not RMSNorm. The report and the configuration do not state the normalization or where it stands, so those values are the modelling file's.
- The configuration's `rope_scaling` is of type `longrope`, with `original_max_position_embeddings` 4096 and `max_position_embeddings` 131072, and carries 64 `long_factor` and 64 `short_factor` values with `long_mscale` and `short_mscale` $1.243163121016122$; `positional-encoding` names [[LongRoPE]], the method the configuration names. The LongRoPE paper does not state the factors it searched for any model, so the numbers the configuration gives are the model's own, not the paper's.
- The report says that the SparseMixer approach trains the sparse router. The wiki has no entry of the routing family for SparseMixer or for top-2 token-choice routing, so `routing` is left empty.
- The modelling file applies no normalization to the queries or keys, but neither the report nor the configuration states this; `qk-norm` is left empty.
- The model card of the released weights (`microsoft2024phi`, https://huggingface.co/microsoft/Phi-3.5-MoE-instruct) gives the release date of August 2024, the MIT licence, the 4.9 trillion training tokens, the composition of the training data and the three post-training stages of supervised fine-tuning, proximal policy optimization and direct preference optimization; the `data` property and the training-token count come from that card, and the report says only that phi-3.5-mini and phi-3.5-MoE incorporate more multilingual and long-text data during mid-training. The wiki has no entry for supervised fine-tuning, so `post-training` names the two that have entries.
- The report and the model card do not state the optimizer, the learning-rate schedule, the batch size, the training precision or whether the model predicts more than the next token, so those properties are left empty.
- The model card says that each token uses 2 of the 16 experts and names no shared expert; `shared-experts` is left empty rather than read a zero into a card that does not state one. The report describes the feed-forward blocks as mixture-of-experts layers and names no dense block, so `dense-layers` is left empty.
