---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 671-billion-parameter Lean 4 prover of April 2025, trained from DeepSeek-V3-Base by supervised fine-tuning on expert-iteration non-CoT data and cold-start subgoal-derived chain-of-thought data, then by reinforcement learning."
axis: architecture
source: "[[ren2025deepseek]]"
locator: "Abstract; Sections 2.2 and 2.3"
# Release
developer: DeepSeek-AI
released: "2025-04-30"
open-weights: true
license: DeepSeek License Agreement
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-Prover-V2-671B/raw/main/config.json
# Size
parameters: 6.71e11
active-parameters: 3.7e10
layers: 61
width: 7168
ffn-width: 2048
head-dimension: 128
attention-heads: 128
key-value-heads: 128
vocabulary: 129280
context-length: 163840
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
# Feed-forward
activation: "[[SwiGLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
connection: "[[Residual connection]]"
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
review: draft
---

**DeepSeek-Prover-V2** is a large language model that writes formal proofs in Lean 4, released by DeepSeek-AI with open weights in a 671-billion-parameter and a 7-billion-parameter size. The 671-billion-parameter model is the one described here: it is DeepSeek-V3-Base-671B, the base model of DeepSeek-V3, after supervised fine-tuning and reinforcement learning, and it has that model's architecture, 61 blocks of width 7168 with multi-head latent attention and mixture-of-experts feed-forward layers of 256 routed experts of width 2048, of which 8 act on each token beside 1 shared expert, and with RMS-normalization and a residual connection around each block. Its cold-start training data is synthesized rather than collected: DeepSeek-V3 decomposes a theorem into subgoals and formalizes them in Lean with `sorry` placeholders, a 7-billion-parameter prover resolves each subgoal, and the composed proof is appended to DeepSeek-V3's chain of thought, which gives the cold-start examples. The model is then trained by [[Expert iteration]] in a curriculum over the subgoals and by reinforcement learning with [[Group relative policy optimization]] and a reward of one for a proof that Lean verifies, and it answers in either a non-chain-of-thought mode, which writes the proof directly, or a chain-of-thought mode, which reasons first, both chosen by the prompt.

```quote
We introduce DeepSeek-Prover-V2, an open-source large language model designed for formal theorem proving in Lean 4, with initialization data collected through a recursive theorem proving pipeline powered by DeepSeek-V3. The cold-start training procedure begins by prompting DeepSeek-V3 to decompose complex problems into a series of subgoals. The proofs of resolved subgoals are synthesized into a chain-of-thought process, combined with DeepSeek-V3’s step-by-step reasoning, to create an initial cold start for reinforcement learning. This process enables us to integrate both informal and formal mathematical reasoning into a unified model. The resulting model, DeepSeek-Prover-V2-671B, achieves state-of-the-art performance in neural theorem proving, reaching $88.9\%$ pass ratio on the MiniF2F-test and solving 47 out of 658 problems from PutnamBench.
```

## Remarks

- The model card says that DeepSeek-Prover-V2-671B "shares the same architecture as DeepSeek-V3", and the report describes no architecture of its own. The numbers of the architecture are therefore those of the configuration file of the released weights, which names the model `DeepseekV3ForCausalLM` and sets `num_hidden_layers` to 61, `hidden_size` to 7168, `intermediate_size` to 18432 in the dense blocks and `moe_intermediate_size` to 2048 in the experts, `first_k_dense_replace` to 3, `num_attention_heads` to 128, `num_key_value_heads` to 128, `qk_nope_head_dim` and `v_head_dim` to 128, `n_routed_experts` to 256, `num_experts_per_tok` to 8, `n_shared_experts` to 1, `vocab_size` to 129280, `tie_word_embeddings` to false, and `hidden_act` to `silu`, which is the gate of the [[SwiGLU]] feed-forward operator, as in the entry of DeepSeek-V3. The configuration's `topk_method` is `noaux_tc`, with `n_group` of 8 and `topk_group` of 4, which is the [[Auxiliary-loss-free load balancing]] of the entry of DeepSeek-V3.
- The entry gives 671 billion parameters, the number in the model's name and in the model card. The index of the released weights counts 684,489,845,504 parameters, which is more; the entry gives the number that the report and the card name. The report does not state how many parameters act on one token. The entry gives 37 billion because the model card states that the architecture is that of DeepSeek-V3, whose entry gives that number.
- The configuration extends the rotary embeddings with YaRN by a factor of 40, from `original_max_position_embeddings` of 4096 to `max_position_embeddings` of 163840, which is the context length of the entry. The report gives a context window of 16,384 tokens for the supervised fine-tuning and a maximum sequence length of 32,768 tokens for the reinforcement learning; neither is the 163,840 of the configuration.
- The key-value heads are the configuration's `num_key_value_heads` of 128, the same number as its query heads, as in the entry of DeepSeek-V3. In multi-head latent attention there are no separate per-head key and value tensors: keys and values are compressed into one latent vector per token.
- The entry leaves the pretraining group empty. The model is not pretrained from scratch: the report gives supervised fine-tuning on DeepSeek-V3-Base-671B with a constant learning rate of 5e-6 in a context window of 16,384 tokens, and then reinforcement learning with [[Group relative policy optimization]], 256 problems per iteration and 32 candidate proofs per problem of at most 32,768 tokens, and it gives no token count, optimizer, batch size or precision. The released weights are stored block-wise in FP8, as the configuration's `quantization_config` says, but that is the format of the weights and not a stated precision of training. `multi-token-prediction` is left empty too: the configuration has one next-token-prediction layer, `num_nextn_predict_layers` of 1, which is a component of the DeepSeek-V3 architecture, and the report does not say whether it was trained.
- The licence is the one the model card names: the use of the models is subject to the Model License, which the card links to the DeepSeek License Agreement of DeepSeek-V3, the name this entry records. The `LICENSE` file in the repository of the weights is the MIT licence of the code; the entry records the licence of the weights.
- The first version of the report is of 30 April 2025, the day the repository of the weights was created.
