---
type: definition
kind: object
family: trained-model
summary: "StepFun's open-weight sparse mixture-of-experts language model of February 2026, with 196B parameters in all, 11B active per token, hybrid sliding-window attention and three multi-token-prediction heads."
aliases: ["Step 3.5 Flash"]
axis: architecture
source: "[[huang2026step]]"
locator: "Section 2.2; Table 6"
# Release
developer: StepFun
released: "2026-02"
open-weights: true
license: "Apache 2.0"
modalities: text
config: https://huggingface.co/stepfun-ai/Step-3.5-Flash/raw/main/config.json
# Size
parameters: 1.9681e11
active-parameters: 1.1e10
layers: 45
width: 4096
ffn-width: 1280
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 128896
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: ["[[Sliding-window attention]]", "[[Grouped-query attention]]"]
layer-pattern: "1 full, then 11 blocks of 3 sliding-window : 1 full"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 288
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.76e13
optimizer: "[[Muon]]"
schedule: "[[Cosine decay]]"
batch-size: "4,096 to 16,384 (global batch size; the report gives no unit), 2,048 for the 32k annealing portion"
precision: [bf16, fp16]
multi-token-prediction: true
data: "Web pages and books or documents crawled and filtered in-house (StepCrawl), code curated with a modified OpenCoder pipeline, pull-request, issue and commit data from GitHub repositories with at least 10 stars, and synthetic and semi-synthetic data for tool use, search agents, software-engineering agents and reasoning (Section 4.2.1)."
# Post-training
post-training: ["[[Reinforcement learning with verifiable rewards]]", "[[Reinforcement learning from human feedback]]"]
reasoning-mode:
distilled-from:
review: draft
---

**Step-3.5-Flash** is StepFun's open-weight sparse mixture-of-experts Transformer language model of February 2026, with 196B parameters in its backbone and 11B active on one token, or 198B and 13B with its three multi-token-prediction heads. Its 45 blocks are 3 with a dense feed-forward block and 42 with a mixture of experts of 288 routed experts plus one shared expert, of which the top 8 routed experts act on a token; each block applies zero-centred [[RMSNorm]] before its sub-blocks and adds their outputs to the residual stream. Attention interleaves three sliding-window layers of window 512 with one full-attention layer, uses [[Grouped-query attention]] with 8 key and value heads, raises the query heads of the sliding-window layers to 96 and multiplies each head's output by a learned input-dependent gate; positions are encoded by [[RoPE]], and queries and keys are normalized before their product. The experts use [[SwiGLU]], and three multi-token-prediction heads, each a sliding-window attention layer and a dense feed-forward block, predict the tokens at offsets 1, 2 and 3 beyond the next token. It was pretrained on 17.6 trillion tokens with [[Muon]], a linear warm-up and a cosine-decayed learning rate, and mid-trained on 750 billion tokens with Muon and a learning rate warmed up over the first 3% of iterations, held constant in Mid-training Stage 1 and decayed to $7.3 \times 10^{-6}$ in Mid-training Stage 2, then post-trained by supervised fine-tuning, domain-specific reinforcement learning, self-distillation into one generalist and MIS-PO.

```quote
As illustrated in Figure 2, Step 3.5 Flash adopts a 45-layer sparse-MoE Transformer backbone (3 dense layers and 42 MoE layers) paired with a specialized hybrid attention layer layout. Each MoE layer contains 288 routed experts plus one shared expert, with a top-$k$ router activating $k{=}8$ experts per token. This configuration maintains an extensive knowledge capacity (196B total parameters) while restricting per-token activation to just 11B, ensuring inference latency remains low enough for highly responsive agent interaction.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`. It agrees with Table 6 of the report on the 45 blocks, the width of 4096, the 8 key and value heads, the head dimension of 128, the 288 routed experts and the 8 that act on a token, the vocabulary of 128,896 tokens, the window of 512 tokens and the 3:1 interleaving of sliding-window and full attention.
- `ffn-width` is the width of one routed expert, the configuration's `moe_intermediate_size` of 1,280, as Table 6 calls the MoE expert hidden size. The dense feed-forward block of the first three layers has the configuration's `intermediate_size` of 11,264.
- `attention-heads` is the configuration's `num_attention_heads` of 64, the query heads of the full-attention layers. The sliding-window layers have 96 query heads, which the configuration gives as `attention_other_setting` and Table 6 as "Query heads (full / SWA) 64 / 96"; the report raises them from 64 to 96 to recover the quality lost by the hybrid layout (Section 2.3).
- The configuration's `layer_types` begins with one `full_attention` layer and then repeats three `sliding_attention` layers and one `full_attention` layer eleven times, which is the leading full-attention layer and the eleven hybrid blocks of Figure 2. It sets `sliding_window` to 512, `use_qk_norm` to true and `tie_word_embeddings` to false, and its `rope_scaling` is of type `llama3` with factor 2 and `original_max_position_embeddings` 131,072; the report gives the rotary base as 10,000 during 4k training and 5,000,000 for the full-attention layers at 128k context.
- The report gives no parameter count in its configuration. [The model card](https://huggingface.co/stepfun-ai/Step-3.5-Flash) states 196.81B parameters in all (196B backbone and 0.81B of head), and Table 6 states 196B of backbone parameters, 11B activated per token, and 198B and 13B with the three multi-token-prediction heads; the report attributes the 0.81B to its three multi-token-prediction heads together. The safetensors record of the released weights counts 199,384,301,376 parameters, which include the input embedding and the output layer. `parameters` is the model card's 196.81B; `active-parameters` is the 11B that Table 6 and the model card give for the backbone.
- `training-tokens` is the 17.6T tokens of pre-training (14.6T at 4k context and 3T from 4k to 32k, Section 4.2.2). The report's introduction says 17.2T; Section 4.2 and the schedule give 17.6T. The 750B tokens of mid-training (386B at 32k context and 364B at 128k context) are not counted.
- The report gives the global batch size as rising from 4,096 to 16,384 over the first 400B tokens and 2,048 for the 32k portion of annealing, without saying whether it counts sequences or tokens; `batch-size` keeps its numbers and says that the unit is not given.
- `precision` is bf16 mixed precision with the Polar Express iteration of Muon in float16: the report says that only that iteration (state and intermediates) is cast to float16 while the rest of the training stays mixed precision (Section 4.1.1), and the released weights are bfloat16.
- The post-training property lists only the methods that have an entry of the catalogue. The report's reinforcement learning uses MIS-PO (Metropolis Independence Sampling-Filtered Policy Optimization) for both verifiable and non-verifiable rewards, and no entry of the `rl-algorithm` family describes MIS-PO, so it is described here and in the body and not linked. Supervised fine-tuning, self-distillation and the generative reward model have no entry either.
- `reasoning-mode` is left empty: the report describes reinforcement learning for long reasoning, but does not say whether the model can answer without a reasoning trace.
- `released` is the month the repository of the released weights was created on Hugging Face (2026-02-01); the technical report is dated 2026-02-11 and [the model's blog page](https://static.stepfun.com/blog/step-3.5-flash/) was updated on 2026-02-12. The licence is the model card's Apache 2.0.
