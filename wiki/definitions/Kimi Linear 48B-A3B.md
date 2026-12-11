---
type: definition
kind: object
family: trained-model
summary: "Moonshot AI's hybrid linear attention model, 48B parameters with 3B active, on Hugging Face as moonshotai/Kimi-Linear-48B-A3B-Instruct."
axis: architecture
source: "[[kimi2025linear]]"
locator: "Section 4; Section 5.4; Section 5.4.1"
# Release
developer: Moonshot AI
released: "2025-10"
open-weights: true
license: MIT
modalities: [text]
config: https://huggingface.co/moonshotai/Kimi-Linear-48B-A3B-Instruct/raw/main/config.json
# Size
parameters: 4.8e10
active-parameters: 3e9
layers: 27
width: 2304
ffn-width: 9216
head-dimension: 128
attention-heads: 32
key-value-heads: 32
vocabulary: 163840
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: ["[[Kimi Delta Attention]]", "[[Multi-head latent attention]]"]
layer-pattern: "3 KDA : 1 MLA"
positional-encoding: "[[NoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing:
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 5.7e12
optimizer:
schedule: "[[Warmup-stable-decay]]"
batch-size: 32M tokens
precision: bf16
multi-token-prediction:
data: "The K2 pretraining corpus"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Kimi Linear 48B-A3B** is Moonshot AI's open-weight mixture-of-experts language model, released under the MIT licence ([[kimi2025linear]]) in which most token mixers are [[Kimi Delta Attention|Kimi Delta Attention (KDA)]], a linear attention that extends the gated delta rule with a gate that decays each feature dimension of the state on its own, and the rest are [[Multi-head latent attention|full attention layers of Multi-head Latent Attention (MLA)]]; the released configuration of the instruction-tuned checkpoint interleaves 3 KDA layers with 1 MLA layer and gives 27 blocks of width 2304, 32 query heads and 32 key and value heads of dimension 128, a vocabulary of 163,840 tokens and a context length of 1,048,576 tokens. Each mixture-of-experts layer holds 256 routed experts of which 8 act on every token, together with one shared expert, the first block is dense, and the feed-forward blocks use the [[SiLU|sigmoid linear unit (SiLU)]]; with 48 billion parameters in all and 3 billion active per forward pass, it was pretrained on 5.7 trillion tokens of the K2 pretraining corpus with the MuonClip optimizer, the [[Warmup-stable-decay]] schedule and a global batch size of 32 million tokens. The full attention layers carry no positional encoding, so the KDA layers, whose recurrent state decays with position carry the whole responsibility for encoding it ([[kimi2025linear]], Section 4).

> [!notation]
> - $N$ — the number of Kimi Delta Attention layers between two full attention layers; the released model has $N = 3$.

```quote
Empirically, a uniform 3:1 ratio, i.e., repeating 3 KDA layers to 1 full MLA layer, provided the best quality–throughput trade-off. [...] In Kimi Linear, we apply NoPE to all full attention (MLA) layers. [...] Each model activates 8 out of 256 experts, including one shared expert, resulting in 48 billion total parameters and 3 billion active parameters per forward pass. [...] Our final released Kimi Linear checkpoint is pretrained using the same procedure, but with an expanded total of 5.7 trillion tokens to match the pretraining tokens of Moonlight.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released instruction-tuned weights ([[kimi2025linear]], `config.json`), whose keys are `num_hidden_layers`, `hidden_size`, `intermediate_size`, `num_attention_heads`, `num_key_value_heads`, `head_dim`, `vocab_size`, `model_max_length`, `tie_word_embeddings`, `num_experts`, `num_experts_per_token`, `num_shared_experts`, `first_k_dense_replace`, `hidden_act` and `linear_attn_config`. Where the report and the configuration differ, the configuration describes the released weights.
- The report gives the parameter counts only as 48 billion total and 3 billion active, and describes the mixture of experts and the first dense layer in prose (Section 5.4); the layer counts of the two token mixers are read from the configuration, which lists 20 KDA layers and 7 MLA layers, 27 blocks in all. The configuration's `head_dim` of 72 is the head dimension of the MLA layers, whose queries and keys carry 128 non-positional and 64 rotary dimensions each; the `linear_attn_config` gives the KDA layers 32 heads of dimension 128, which the report states (Section 4: the key and value head dimensions are set to 128 for all experiments).
- The report names the pretraining optimizer MuonClip (Section 5.4.1), a variant of Muon with QK-clip introduced in the Kimi K2 report; the wiki has no entry for it, so the `optimizer` property is left empty.
- The report describes the post-training as a multi-stage supervised fine-tuning that extends the Kimi K2 SFT data with reasoning tasks, followed by reinforcement learning on mathematics, code and STEM prompts that uses the RL algorithm of K1.5 with truncated importance sampling and the PTX loss (Section 5.4.2). The catalogue holds no entry that these name, so `post-training` is left empty.
- The report gives the context window of the 1.4T-token comparisons as 4,096 tokens and the context of the released checkpoint as up to 1 million tokens (Section 5.4.1); the configuration's `model_max_length` of 1,048,576 is that of the released weights. The configuration also gives the precision of the released weights as bfloat16; the report states no training precision.
- The model card on Hugging Face, which the report's own links point to ([[kimi2025linear]], `url`), gives the licence of the weights (MIT) and the model as text generation, with the base and instruction-tuned checkpoints; the plan of the catalogue names the repository of the instruction-tuned checkpoint.
- The routing of the mixture of experts is not named by the report beyond the counts above; the configuration gives a sigmoid router activation, grouped top-k selection and a scaling factor on the routed experts, and the wiki holds no routing entry that states this rule, so `routing` is left empty.
- The report does not state whether the model is trained to predict more than the next token, and the configuration gives no multi-token prediction layers (`num_nextn_predict_layers: 0`); `multi-token-prediction` is left empty rather than set to no, since neither source says so in words.
