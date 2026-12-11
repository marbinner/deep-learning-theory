---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 671-billion-parameter mixture-of-experts reasoning language model of January 2025, post-trained from DeepSeek-V3-Base by reinforcement learning and released with open weights as deepseek-ai/DeepSeek-R1."
axis: architecture
source: "[[deepseekai2025incentivizing]]"
locator: "Section 3; Appendix A.1"
# Release
developer: DeepSeek-AI
released: "2025-01"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-R1/raw/main/config.json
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
post-training: ["[[Group relative policy optimization]]", "[[Reinforcement learning from human feedback]]"]
review: draft
---

**DeepSeek-R1** is a 671-billion-parameter mixture-of-experts language model of DeepSeek-AI with 37 billion parameters active on each token, post-trained from DeepSeek-V3-Base by a pipeline of cold-start supervised fine-tuning, [[Group relative policy optimization]] with rule-based rewards, rejection sampling and a second round of supervised fine-tuning on about 800,000 samples, and a final reinforcement-learning stage with reward models for helpfulness and harmlessness. Its 61 blocks use [[Multi-head latent attention]] with 128 heads. The first three blocks have a dense feed-forward layer, and the other 58 are mixture-of-experts layers with 256 routed experts and one shared expert, of which eight routed experts act on a token. It is trained to produce a long chain of thought before its final answer.

```quote
Although DeepSeek-R1-Zero exhibits strong reasoning capabilities, it faces several issues. DeepSeek-R1-Zero struggles with challenges like poor readability, and language mixing, as DeepSeek-V3-Base is trained on multiple languages, especially English and Chinese. To address these issues, we develop DeepSeek-R1, whose pipeline is illustrated in Figure 2. In the initial stage, we collect thousands of cold-start data that exhibits a conversational, human-aligned thinking process. RL training is then applied to improve the model performance with the conversational thinking process and language consistency. Subsequently, we apply rejection sampling and SFT once more. This stage incorporates both reasoning and non-reasoning datasets into the SFT process, enabling the model to not only excel in reasoning tasks but also demonstrate advanced writing capabilities. To further align the model with human preferences, we implement a secondary RL stage designed to enhance the model's helpfulness and harmlessness while simultaneously refining its reasoning capabilities.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which names the model `DeepseekV3ForCausalLM` and uses the keys `num_hidden_layers`, `hidden_size`, `intermediate_size`, `moe_intermediate_size`, `num_attention_heads`, `num_key_value_heads`, `qk_nope_head_dim`, `v_head_dim`, `vocab_size` and `max_position_embeddings`. It agrees with the report, which gives 671 billion total and 37 billion activated parameters and says that the model is built on DeepSeek-V3-Base with multi-head latent attention, an auxiliary-loss-free load-balancing strategy and multi-token prediction.
- The feed-forward width of 2048 is that of one routed expert or of the shared expert, from the configuration's `moe_intermediate_size`; the three dense layers have a feed-forward width of 18432, from `intermediate_size`, and the configuration's `first_k_dense_replace` of 3 says how many blocks they are. The entry gives the width of one expert because 58 of the 61 blocks are mixture-of-experts blocks.
- The head dimension of 128 is the configuration's `qk_nope_head_dim` and `v_head_dim`; a query and a key carry 64 further dimensions for the rotary position embedding, `qk_rope_head_dim`, so the width of a query or key before the product is 192.
- The configuration's `num_key_value_heads` of 128 is the number of key and value heads that the latent key-value projection produces, one for each of the 128 query heads; the keys and values themselves are compressed into a latent vector of rank 512, `kv_lora_rank`, with a query latent of rank 1536, `q_lora_rank`.
- The 14.8 trillion pretraining tokens and the data are those of DeepSeek-V3-Base, from Appendix A.1: DeepSeek-R1 is post-trained from that checkpoint and the report gives no pretraining of its own. In the same way the multi-token-prediction head is part of the released configuration, `num_nextn_predict_layers` of 1, and Appendix A.1 describes it as a component of DeepSeek-V3.
- The configuration's `max_position_embeddings` gives 163840 positions, with a rotary scaling of type `yarn`, factor 40 and an original maximum of 4096, from `rope_scaling`; that is the position table of the released configuration, 40 times the 4096 positions it was scaled from, and not the context length the model is made for. The model card of the released weights gives the context length as 128K, which the entry records; the report gives no context length of its own.
- The report gives the second reinforcement-learning stage 1,700 steps, with general instruction data and preference rewards in the final 400 steps, and the entry names [[Reinforcement learning from human feedback]] because that stage trains a reward model on 66,000 preference pairs judged by DeepSeek-V3 for helpfulness and one on 106,000 prompts annotated as safe or unsafe for harmlessness, and optimizes the policy against them. The two supervised fine-tuning stages and the cold-start data are described in Sections 3 and B.3.
- The entry leaves `optimizer`, `schedule`, `batch-size` and `precision` empty: they belong to the pretraining of DeepSeek-V3-Base, which the report does not give. It leaves `norm-placement`, `connection` and `qk-norm` empty because neither the report nor the configuration states them.
- The entry leaves `reasoning-mode` empty. The report fixes a template that requires a reasoning process before the final answer (Section 2.3) and gives the model long chains to think with (Section E.4), but it does not say that every answer reasons at length: Section 6 says the model uses fewer tokens to solve simple tasks and more for complex ones, and reports overthinking on simpler questions.
- The configuration's routing scores are sigmoid, `scoring_func`, with `n_group` 8 and `topk_group` 4 groups, `topk_method` `noaux_tc` and a routed scaling factor of 2.5; the entry has no property for these, and records the load balancing under `routing`.