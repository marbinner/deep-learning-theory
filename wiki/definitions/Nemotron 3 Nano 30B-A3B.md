---
type: definition
kind: object
family: trained-model
summary: "NVIDIA's open-weight mixture-of-experts hybrid Mamba-Transformer language model of December 2025, with 31.6 billion parameters of which 3.2 billion act on each token."
axis: architecture
source: "[[nvidia2025nemotron3nano]]"
locator: "Section 2.1, Table 1; Sections 2.3 to 2.5, 3.1 to 3.3 and 4"
# Release
developer: NVIDIA
released: "2025-12-15"
open-weights: true
license: NVIDIA Nemotron Open Model License
modalities: text
config: https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Nano-30B-A3B-BF16/raw/main/config.json
# Size
parameters: 3.16e10
active-parameters: 3.2e9
layers: 52
width: 2688
ffn-width: 1856
head-dimension: 128
attention-heads: 32
key-value-heads: 2
vocabulary: 131072
context-length: 1000000
tied-embeddings: false
# Attention
token-mixer: ["[[Mamba-2]]", "[[Grouped-query attention]]"]
layer-pattern: "6 attention layers among 52; the configuration's pattern is MEMEM*EMEMEM*EMEMEM*EMEMEM*EMEMEM*EMEMEMEM*EMEMEMEME, with M a Mamba-2 layer, E a mixture-of-experts layer and * an attention layer"
positional-encoding: "[[NoPE]]"
qk-norm:
# Feed-forward
activation: "[[Squared ReLU]]"
experts: 128
active-experts: 6
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 2.5e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "3072 sequences of 8192 tokens, about 25 M tokens"
precision:
multi-token-prediction:
data: "Text in fifteen categories, with multilingual data in nineteen languages: web crawl, code, mathematics, Wikipedia, academic text and synthetic question-answer and reasoning data, in two phases"
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]", "[[Group relative policy optimization]]"]
reasoning-mode: switchable
distilled-from:
review: draft
---

**Nemotron 3 Nano 30B-A3B** is an open-weight mixture-of-experts hybrid Mamba-Transformer language model released by NVIDIA, with 31.6 billion parameters in all and 3.2 billion that act on one token, 3.6 billion including the embeddings. Its 52 layers follow the hybrid pattern of the earlier Nemotron-H models, [[Nemotron-H-56B]] among them: 23 Mamba-2 state-space layers, 23 mixture-of-experts layers, and 6 grouped-query attention layers, each attention layer with 32 query heads of dimension 128 and 2 key and value heads. Each mixture-of-experts layer holds 128 routed experts of width 1856 and one shared expert of width 3712, and sends each token to 6 of its 128 routed experts through a learned sigmoid router, with auxiliary-loss-free load balancing and a standard load-balancing loss; the experts use the squared ReLU activation, the normalization is RMSNorm, and no positional encoding is used. It was pretrained on 25 trillion tokens of text in fifteen categories, with multilingual data in nineteen languages, in a phase of 23.5 trillion diverse tokens and a phase of 1.5 trillion high-quality tokens, with AdamW, a warmup-stable-decay schedule from a maximum rate of 0.001 to 0.00001, a sequence length of 8192 and a batch of 3072 sequences, about 25 million tokens, followed by a long-context phase of 121 billion tokens. It was post-trained by supervised fine-tuning, by multi-environment reinforcement learning from verifiable rewards with synchronous GRPO, and by reinforcement learning from human feedback with a generative reward model, and it can answer with or without a reasoning trace and under a reasoning-token budget. The post-trained model was quantized to FP8 for release, with the weights, activations and key-value cache in FP8 and the six attention layers, the six Mamba layers that feed them and the Conv1D inside all the Mamba layers kept in BF16.

```quote
Nemotron 3 Nano 30B-A3B Base builds upon the hybrid Mamba-Transformer architecture of our older Nemotron-H (NVIDIA, 2025e) and Nemotron 2 Nano (NVIDIA, 2025d) models by replacing the standard FFN layers with sparse Mixture-of-Experts (MoE) (Shazeer et al., 2017) layers. The MoE layers help us achieve better accuracy at a fraction of the active parameter count. Nemotron 3 Nano 30B-A3B Base contains 31.6B total parameters out of which 3.2B are active (3.6B including embeddings) per forward pass. To achieve the best accuracy, we use a granular MoE architecture along with shared experts (Dai et al., 2024). For the MoE layers, we use squared ReLU activation and a standard learnt MLP router with sigmoid gating. We do not use any positional embeddings, dropout, or bias on linear layers. We use RMSNorm for normalization and un-tie embedding and projection weights.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`. It agrees with Table 1 of the report on the 52 layers, the width of 2688, the 32 query heads of dimension 128, the 2 key and value heads, the 128 routed experts of width 1856 and the 6 that act on a token. It gives what the table does not: the vocabulary of 131,072 tokens, the untied input and output embeddings, the one shared expert of width 3712, the pattern of the attention layers and the configuration's default context of 262,144 tokens.
- Table 1 of the report gives two shared experts, while the configuration sets `n_shared_experts` to 1 with a shared-expert width of 3712, twice the width of a routed expert, and the model card says "128 experts plus 1 shared expert". The entry gives the configuration's one shared expert of width 3712.
- The configuration's `hybrid_override_pattern` is `MEMEM*EMEMEM*EMEMEM*EMEMEM*EMEMEM*EMEMEMEM*EMEMEMEME`, with `M` a Mamba-2 layer, `E` a mixture-of-experts layer and `*` an attention layer: 23 Mamba-2 layers, 23 mixture-of-experts layers and 6 attention layers, which agrees with the report's "6 out of 52 layers" of self-attention and the model card's 23 and 6.
- `ffn-width` is the width of one routed expert, the configuration's `moe_intermediate_size` of 1856 and the report's Expert Dimension. The shared expert's width is the configuration's `moe_shared_expert_intermediate_size` of 3712.
- The report and the model card state that the model supports up to one million tokens, and the entry gives that maximum. The configuration's `max_position_embeddings` is 262,144, which the card says is the default context in the Hugging Face configuration because of the memory a longer context takes; the longer context is reached by raising the setting.
- The report gives 31.6 billion parameters in all and 3.2 billion active, 3.6 billion including the embeddings; the model card rounds these to 30 billion and 3.5 billion. The entry follows the report.
- The report states that no positional embeddings are used, and the model card describes no position encoding. The configuration carries `rope_theta` and `partial_rotary_factor` keys, but the report's statement is that no positional embedding is used; the entry links [[NoPE]], the catalogue's entry for that choice, which is stated for decoder-only Transformers, while here only 6 of the 52 layers are attention.
- The report does not state where the normalization stands relative to a block, does not describe the residual connections and does not mention QK-norm, so `norm-placement`, `connection` and `qk-norm` are empty.
- The report says that the standard feed-forward layers are replaced by mixture-of-experts layers, and the configuration's pattern has no dense feed-forward layer, so `dense-layers` is 0.
- The report names the activation of the experts as squared ReLU, and the configuration's `mlp_hidden_act` is `relu2`. The wiki plans [[Squared ReLU]] but has not written it.
- The routing is a standard learned MLP router with sigmoid gating, and the report applies DeepSeek's auxiliary-loss-free load balancing with an update rate of 0.001 together with a standard load-balancing loss of coefficient 0.0001. The entry links [[Auxiliary-loss-free load balancing]], the routing entry that describes the balancing rule.
- The model was pretrained on 25 trillion tokens, and the long-context phase used 121 billion tokens (Section 2.5); `training-tokens` gives the report's 25 trillion.
- The base checkpoint is BF16 and the model was post-trained in BF16 before the FP8 quantization (Section 4), but the report does not state the number formats of the pretraining computation, so `precision` is empty.
- `post-training` names [[Reinforcement learning from human feedback]] and [[Group relative policy optimization]], the RLHF and RLVR stages; the report also describes supervised fine-tuning, for which the catalogue has no procedure entry.
- The report gives no number of training tokens for the supervised fine-tuning or the reinforcement learning, and it describes no multi-token-prediction layer and no distillation, so `multi-token-prediction` and `distilled-from` are empty.
- The release date is the model card's December 15, 2025, at [the model card](https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Nano-30B-A3B-BF16); the report is dated 2025-12-23. The licence is the card's NVIDIA Nemotron Open Model License.
