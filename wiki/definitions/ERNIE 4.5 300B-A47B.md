---
type: definition
kind: object
family: trained-model
summary: "Baidu's post-trained text-only mixture-of-experts language model of June 2025, with 300B parameters of which 47B act on each token, released with open weights."
axis: architecture
source: "[[ERNIE-4.5-300B-A47B model card]]"
locator: "Model Overview"
# Release
developer: Baidu
released: "2025-06"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/baidu/ERNIE-4.5-300B-A47B-PT/raw/main/config.json
# Size
parameters: 3.0e11
active-parameters: 4.7e10
layers: 54
width: 8192
ffn-width: 3584
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 103424
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SwiGLU]]"
experts: 64
active-experts: 8
shared-experts: 0
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
# Pretraining
optimizer: "[[Adam]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: 65M tokens
precision: fp8
multi-token-prediction: true
data: Web pages, academic papers, documents, images and videos, with synthetic data for mathematics, factual knowledge and programming code
# Post-training
post-training: ["[[Proximal policy optimization]]", "[[Direct preference optimization]]"]
reasoning-mode: none
review: draft
---

**ERNIE 4.5 300B-A47B** is the post-trained text-only member of Baidu's ERNIE 4.5 family: a Transformer language model whose 54 blocks have a width of 8192, grouped-query attention with 64 query heads and 8 key and value heads, and a feed-forward block that is a fine-grained mixture of 64 experts, of which 8 act on each token, for 300 billion parameters in all and 47 billion that act on a token. The first three blocks have a dense feed-forward block and the other 51 route each token to its 8 highest-scoring experts, with an auxiliary load-balancing loss, and the experts hold more than 90% of the parameters. It is the text-only part of the multimodal ERNIE 4.5 architecture of the [[ERNIE 4.5 Technical Report|technical report]]: after multimodal pre-training on text and vision, the vision experts, the vision encoder and the adapter are removed, and the text-specific parameters are post-trained with supervised fine-tuning on 2.3 million samples, followed by reinforcement learning in the proximal policy optimization framework with unified preference optimization, which integrates a direct preference optimization loss into the PPO framework.

```quote
ERNIE-4.5-300B-A47B is a text MoE Post-trained model, with 300B total parameters and 47B activated parameters for each token.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 2 of the report on the depth of 54, the 64 query heads and 8 key and value heads, the 64 experts with 8 activated and the context length of 131072, and it gives the width of 8192, the vocabulary of 103424, the untied input and output embeddings and the three dense layers, which Table 2 does not list.
- The width of one expert is 3584, from `moe_intermediate_size`. The three dense feed-forward blocks have a width of 28672, from `intermediate_size`; the entry gives the width of an expert because the model is a mixture of experts.
- The report gives no head dimension; the configuration's width of 8192 over 64 query heads gives 128.
- The report's Table 2 gives 424B parameters in all for the A47B model, while the released text-only model has 300B total parameters and 47B activated, as the model card states. The entry follows the model card.
- The report gives no number of pre-training tokens, so `training-tokens` is empty; it says only that the text-only stage begins with trillions of tokens.
- The report names Adam as the optimizer, modified in a manner analogous to AdamW so that the router orthogonalization loss updates the router weights without interfering with Adam's gradient estimates. The entry links [[Adam]] and not [[AdamW]] for that reason, although the report gives weight decay 0.1.
- The report names the schedule as warmup-stable-decay, the batch size as 65M tokens and the training precision as FP8 mixed precision.
- The normalization and the activation are named in the report's figures, which label the blocks RMSNorm and the feed-forward gate SwiGLU; the configuration's `rms_norm_eps` and `hidden_act: silu` agree. The report does not state the placement of the normalization, the residual connections or QK-norm, so `norm-placement`, `connection` and `qk-norm` are empty.
- The report describes the routing as fine-grained top-k routing, in which text tokens go to text experts (Section 2.1), and the configuration sets `moe_k` to 8, a router auxiliary-loss coefficient of 0.001 and no shared experts. The wiki has no entry for this routing: the page it plans, [[Sparsely-gated mixture of experts]], is not written, and its router is noisy, which the report does not describe, so `routing` is empty.
- The report equips ERNIE 4.5 with a Multi-Token Prediction (MTP) module, which it uses for speculative decoding at inference (Section 6.2.3), and the configuration sets `num_nextn_predict_layers` to 1, so `multi-token-prediction` is true.
- The report is dated June 29, 2025 and describes the models of that release; `released` gives the month.
- Table 1 of the report lists the model as non-thinking, which is `reasoning-mode: none`.
- The model card repeats the 64 vision experts with 8 activated of the multimodal models in its table, and the text-only model has none: the entry's `experts` counts the 64 text experts, and `shared-experts` is 0, from the configuration.
- The card's table gives the training stage as pretraining, while its own sentence calls the model post-trained and Section 4 of the report describes the post-training of the text-specific parameters; the entry follows the sentence and the report.
