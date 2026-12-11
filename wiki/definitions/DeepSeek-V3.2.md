---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's open-weight reasoning model of December 2025, counted at 685B parameters by the model card of its released weights, adding DeepSeek Sparse Attention to DeepSeek-V3.1-Terminus through continued training."
axis: architecture
source: "[[deepseekai2025deepseekv32]]"
locator: "Section 2.1, Sections 2.1.1 and 3"
# Release
developer: DeepSeek
released: "2025-12"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-V3.2/raw/main/config.json
# Size
parameters: 6.85e11
layers: 61
width: 7168
ffn-width: 2048
head-dimension: 128
attention-heads: 128
vocabulary: 129280
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: ["[[DeepSeek Sparse Attention]]", "[[Multi-head latent attention]]"]
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SiLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing: "[[DeepSeekMoE]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
data: the 128K long-context extension data of DeepSeek-V3.1-Terminus; 2.1B tokens for the indexer warm-up and 943.7B for the sparse training stage
# Post-training
post-training: ["[[Group relative policy optimization]]"]
reasoning-mode: switchable
review: draft
---

**DeepSeek-V3.2** is a 685-billion-parameter Mixture-of-Experts language model of DeepSeek, released in December 2025 with open weights under the MIT licence, whose architecture carries the same numbers as DeepSeek-V3.1-Terminus and whose one modification against it is [[DeepSeek Sparse Attention]], added through continued training. It is a decoder-only Transformer whose architecture the configuration of the released weights gives as 61 layers of width 7168, its attention is [[Multi-head latent attention]] in its MQA mode, with 128 query heads of dimension 128 and one latent key-value vector shared across all query heads, and its rotary position embeddings are scaled by YaRN. Every layer but the first three dense ones is a [[DeepSeekMoE]] layer of 256 routed experts of width 2048, 8 of them active per token and 1 shared expert on every token, and the blocks sit on a residual stream under pre-normalization with [[RMSNorm]] and the [[SiLU]] activation in the feed-forward blocks. It was continued-trained from the DeepSeek-V3.1-Terminus base checkpoint on the 128K long-context extension data of that model — 2.1B tokens to warm up the lightning indexer and 943.7B for the sparse stage — and post-trained by specialist distillation and one mixed [[Group relative policy optimization]] stage that merges reasoning, agent and human alignment, in a model whose released weights the model card serves with a switchable thinking mode.

```quote
DeepSeek-V3.2 uses exactly the same architecture as DeepSeek-V3.2-Exp. Compared with DeepSeek-V3.1-Terminus, the last version of DeepSeek-V3.1, the only architectural modification of DeepSeek-V3.2 is the introduction of DeepSeek Sparse Attention (DSA) through continued training. [...] Starting from a base checkpoint of DeepSeek-V3.1-Terminus, whose context length has been extended to 128K, we perform continued pre-training followed by post-training to create DeepSeek-V3.2. [...] For both stages, the distribution of training data is totally aligned with the 128K long context extension data used for DeepSeek-V3.1-Terminus. [...] In this sparse training stage, we use a learning rate of $7.3\times 10^{-6}$, and select 2048 key-value tokens for each query token. We train both the main model and the indexer for $15000$ steps, with each step consisting of 480 sequences of 128K tokens, resulting in a total of 943.7B tokens. [...] For DeepSeek-V3.2, we still adopt Group Relative Policy Optimization (GRPO) (Shao et al., 2024; DeepSeek-AI, 2025) as the RL training algorithm. As DeepSeek-V3.2-Exp, we merge reasoning, agent, and human alignment training into one RL stage.
```

## Remarks

- The report gives no total parameter count of DeepSeek-V3.2 beyond the model card's, no pre-training token count, no optimizer and no learning-rate schedule, and so the entry leaves `active-parameters`, `training-tokens`, `optimizer` and `schedule` out: `parameters` is the model card's 685 billion, the numbers of the inherited architecture are those of the DeepSeek-V3 report ([[deepseekai2024deepseekv3]]), and the continued training of the report consumed 2.1B tokens in the indexer warm-up and 943.7B in the sparse stage, which the entry records under `data` rather than as a pre-training total.
- The report says only that DeepSeek-V3.2 supports a maximum context length of 128K, which is what `context-length` records; the configuration file of the released weights gives `max_position_embeddings` 163840, larger than the context the report says the model supports, and the YaRN scaling of the configuration keeps `original_max_position_embeddings` 4096. Where the two disagree, this note follows the report.
- The configuration gives `num_key_value_heads` 128, which matches the 128 query heads; under the MQA mode of MLA that the report describes, the 128 heads of the configuration share the one latent key-value vector of `kv_lora_rank` 512 rather than hold 128 separate key and value states, so the entry leaves `key-value-heads` out instead of writing 128.
- The head dimension of the configuration is split: `qk_nope_head_dim` 128 and `qk_rope_head_dim` 64 for the queries and keys, and `v_head_dim` 128 for the values; `head-dimension` records 128, the value dimension and the non-rope query-key dimension, and the DeepSeek-V3 report ([[deepseekai2024deepseekv3]]) writes the decoupled rotary key as of dimension 64, which the configuration's `qk_rope_head_dim` matches.
- The parameter count is 685 billion as the model card of the released weights counts it; counting the architecture of the configuration gives about 680 billion, the difference resting on what the card counts of the embeddings and of the multi-token prediction module, which the report does not describe.
- The released weights are stored in FP8 (`quantization_config` of the configuration), while the configuration's `torch_dtype` is bfloat16; the report states no number format of the continued training, so `precision` is left out. The configuration carries `num_nextn_predict_layers` 1, the multi-token prediction module of DeepSeek-V3, and `qk-norm` is left out because the report states no query-key normalization for DeepSeek-V3.2.
- The report describes six specialist domains — mathematics, programming, general logical reasoning, general agentic tasks, agentic coding and agentic search — in addition to writing tasks and general question-answering, each fine-tuned from the same pretrained base and supporting both thinking and non-thinking modes, and the model card of the released weights serves it with a switchable thinking mode, which is what `reasoning-mode: switchable` records. The experimental variant DeepSeek-V3.2-Speciale is trained exclusively on reasoning data with a reduced length penalty, and is reported with results on mathematics competitions (IMO 2025 and CMO 2025) and on coding competitions (IOI 2025 and the ICPC World Finals 2025).