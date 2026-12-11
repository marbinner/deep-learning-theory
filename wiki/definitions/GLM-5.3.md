---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's open-weight 753-billion-parameter mixture-of-experts language model of August 2026, sharing the GLM-5.2 base model and post-trained for coding and long-horizon work."
axis: architecture
source: "[[GLM-5.3 model card]]"
locator: "Model card"
# Release
developer: Zhipu AI
released: "2026-08"
open-weights: true
license: GLM-5.3 License
modalities: text
config: https://huggingface.co/zai-org/GLM-5.3/raw/main/config.json
# Size
parameters: 753329940480
active-parameters:
layers: 78
width: 6144
ffn-width: 2048
head-dimension: 256
attention-heads: 64
key-value-heads: 64
vocabulary: 154880
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: ["[[Multi-head latent attention]]", "[[DeepSeek Sparse Attention]]"]
layer-pattern: "78 layers of MLA with DSA; 21 layers run a full indexer and 57 reuse the top-k of the last full one"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: true
data:
# Post-training
post-training:
reasoning-mode: always
distilled-from:
review: draft
---

**GLM-5.3** is Zhipu AI's open-weight language model of August 2026, a mixture-of-experts Transformer that shares the base model of GLM-5.2 and is post-trained for coding and long-horizon tasks, with an emergent cyber capability. Its 78 blocks carry [[Multi-head latent attention]] with [[DeepSeek Sparse Attention]]: a lightning indexer chooses the 2048 keys each query reads, and 21 of the 78 layers run their own indexer while the other 57 reuse the top-k of the last full one. The first three blocks have a dense feed-forward layer of width 12288; the other 75 send each token to 8 of 256 routed experts of width 2048, together with one shared expert under [[Auxiliary-loss-free load balancing]]. The released weights hold one further block, the multi-token-prediction layer; 751,226,191,872 of their parameters are in FP8 (e4m3), 2,103,729,152 in BF16 and 19,456 in F32. [[RoPE]] with a base of 8000000 gives the positions, [[RMSNorm]] stands before attention and before the feed-forward block in every layer, and the feed-forward blocks use [[SwiGLU]]. The model takes text, has a vocabulary of 154880 tokens and a context of 1048576 tokens, and its thinking budget is set to `low`, `high` or `max`.

```quote
GLM-5.3 uses the same base model as GLM-5.2 — every gain comes from post-training. Compared with GLM-5.2, it is much better at complex coding and long-horizon tasks:
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights. It gives 78 hidden layers, of which the first three are dense and the other 75 sparse, and it counts the multi-token-prediction layer separately in `num_nextn_predict_layers`. The [[glmteam2026vibe|GLM-5 report]] that the card cites as its technical report gives three dense and 75 mixture-of-experts layers and one multi-token-prediction layer as well, and agrees on the width of 6144, the dense feed-forward width of 12288, the expert width of 2048, the 64 attention heads, the vocabulary of 154880 and the expert counts; the report's prose says that it reduces the layer count to 80, while its Table 10 lists three dense layers, 75 mixture-of-experts layers and one multi-token-prediction layer, and its 744 billion parameters exclude the word embeddings and the output layer.
- The head dimension is 256: the configuration's `qk_head_dim` is the sum of `qk_nope_head_dim` 192 and `qk_rope_head_dim` 64, and `v_head_dim` is 256. Its `head_dim` key is 192 in the JSON and the implementation re-points it to the 64 rotary dimensions, so it is not the width of a head.
- The report's Table 10 marks the key-value heads with a dash, because multi-latent attention derives keys and values from a shared latent; the configuration sets `num_key_value_heads` to 64, the same as the attention heads, and the entry uses that.
- The entry gives the width of one expert, 2048, as the feed-forward width, because 75 of the 78 blocks are sparse; the dense blocks have a width of 12288. The released checkpoint has 753,329,940,480 parameters, which the card displays as 753B; the repository's safetensors metadata divides them into 751,226,191,872 in FP8 (e4m3), 2,103,729,152 in BF16 and 19,456 in F32.
- The card states that every gain over GLM-5.2 comes from post-training but names no method of post-training, and neither the card nor the configuration reports the number of pretraining tokens, the optimizer, the schedule, the batch size or the precision of training. The GLM-5 report's figures for those belong to GLM-5 and are not entered here. The report gives 40 billion active parameters for GLM-5; no source states the number for GLM-5.3, so `active-parameters` is empty. The card gives three thinking budgets, `low`, `high` and `max`, with `max` as the default, and no level that turns reasoning off, so `reasoning-mode` is always.
- The weights are released under the GLM-5.3 License: it permits use, modification and redistribution, and requires a security review by Z.AI before commercial use by a model-as-a-service business whose revenue exceeds 10 billion US dollars over twelve months.
- Neither the report nor the configuration states the residual connection around each block, so `connection` is left empty, although the blocks have the structure of a pre-norm Transformer. `qk-norm` is also empty: the configuration normalizes the compressed latent of the queries and of the keys and values, not the queries and keys of each head before their product.