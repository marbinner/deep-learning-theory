---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 671-billion-parameter mixture-of-experts reasoning language model of January 2025, trained from DeepSeek-V3-Base by reinforcement learning alone and released with open weights as deepseek-ai/DeepSeek-R1-Zero."
axis: architecture
source: "[[deepseekai2025incentivizing]]"
locator: "Section 2, Sections 2.2 and 2.3; Appendix A.1; Appendix B.4.4"
# Release
developer: DeepSeek-AI
released: "2025-01"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-R1-Zero/raw/main/config.json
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
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SiLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
# Pretraining
training-tokens: 1.48e13
multi-token-prediction: true
data: Plain web pages and e-books, mostly Chinese and English, without synthetic data
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: always
review: draft
---

**DeepSeek-R1-Zero** is a 671-billion-parameter mixture-of-experts language model of DeepSeek-AI with 37 billion parameters active on each token, post-trained from DeepSeek-V3-Base by [[Group relative policy optimization]] with rule-based rewards alone, with no supervised fine-tuning before it. Its 61 blocks use [[Multi-head latent attention]] with 128 heads. The first three blocks have a dense feed-forward layer with the [[SiLU]] activation, and the other 58 are mixture-of-experts layers with 256 routed experts and one shared expert, of which eight routed experts act on a token, the router using the [[Auxiliary-loss-free load balancing]] strategy. What is particular to it is its post-training: the reward is rule-based, an accuracy reward that checks whether the final answer is correct and a format reward that requires the reasoning process within designated tags, and no neural reward model is used; during the reinforcement learning the average pass@1 on AIME 2024 rises from 15.6% to 77.9%, to 86.7% with self-consistency decoding. It is trained to produce a reasoning process first and the final answer after, within `</think>` and `</answer>` tags.

```quote
We begin by elaborating on the training of DeepSeek-R1-Zero, which relies exclusively on reinforcement learning without supervised fine-tuning. To facilitate large-scale RL efficiency, we adopt Group Relative Policy Optimization (GRPO) (Shao et al., 2024).
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which names the model `DeepseekV3ForCausalLM` and uses the keys `num_hidden_layers`, `hidden_size`, `intermediate_size`, `moe_intermediate_size`, `num_attention_heads`, `num_key_value_heads`, `qk_nope_head_dim`, `v_head_dim`, `vocab_size` and `max_position_embeddings`. It agrees with the report, which gives 671 billion total and 37 billion activated parameters and says that the model is built on DeepSeek-V3-Base with multi-head latent attention, an auxiliary-loss-free load-balancing strategy and multi-token prediction.
- The feed-forward width of 2048 is that of one routed expert or of the shared expert, from the configuration's `moe_intermediate_size`; the three dense layers have a feed-forward width of 18432, from `intermediate_size`, and the configuration's `first_k_dense_replace` of 3 says how many blocks they are. The entry gives the width of one expert because 58 of the 61 blocks are mixture-of-experts blocks.
- The head dimension of 128 is the configuration's `qk_nope_head_dim` and `v_head_dim`; a query and a key carry 64 further dimensions for the rotary position embedding, `qk_rope_head_dim`, so the width of a query or key before the product is 192.
- The configuration's `num_key_value_heads` of 128 is the number of key and value heads that the latent key-value projection produces, one for each of the 128 query heads; the keys and values themselves are compressed into a latent vector of rank 512, `kv_lora_rank`, with a query latent of rank 1536, `q_lora_rank`.
- The 14.8 trillion pretraining tokens and the data are those of DeepSeek-V3-Base, from Appendix A.1: DeepSeek-R1-Zero is trained on top of that checkpoint and the report gives no pretraining of its own. In the same way the multi-token-prediction head is part of the released configuration, `num_nextn_predict_layers` of 1, and Appendix A.1 describes it as a component of DeepSeek-V3.
- The configuration's `max_position_embeddings` gives 163840 positions, with a rotary scaling of type `yarn`, factor 40 and an original maximum of 4096, from `rope_scaling`; that is the position table of the released configuration, 40 times the 4096 positions it was scaled from, and not the context length the model is made for. The model card of the released weights gives the context length as 128K, which the entry records; the report gives no context length of its own.
- The report gives the training of DeepSeek-R1-Zero a learning rate of 3e-6, a KL coefficient of 0.001 and a sampling temperature of 1, and runs it for 10,400 steps, 1.6 epochs over the prompts, 32 unique questions per step giving a batch of 512 (Section 2.1); it reports the run on 64×8 H800 GPUs for about 198 hours, 101K H800 GPU hours in total (Appendix B.4.4, Table 7). These are the numbers of the reinforcement learning, not of the pretraining, and the catalogue's `optimizer` and `schedule` properties name the pretraining's, which the report does not give; they are left empty.
- The entry leaves `layer-pattern`, `qk-norm`, `norm-placement` and `connection` empty: neither the report nor the configuration states them.
- `reasoning-mode` is `always`: the report fixes a template that requires the model to first produce a reasoning process and then the final answer, within `</think>` and `</answer>` tags (Section 2.3, Table 1), and the format reward enforces those tags (Section 2.2).
- The report gives no `distilled-from`: DeepSeek-R1-Zero is trained from DeepSeek-V3-Base by reinforcement learning, not on the outputs of another model. It is the model whose self-discovered reasoning trajectories the report says are distilled to train other models (Section A.2); the distilled DeepSeek-R1-Distill models are trained on data generated with DeepSeek-R1, not on DeepSeek-R1-Zero's outputs.