---
type: definition
kind: object
family: trained-model
summary: "Moonshot AI's 1.04-trillion-parameter mixture-of-experts language model of July 2025, with 32.6 billion parameters active per token and open weights."
axis: architecture
source: "[[kimi2025agentic]]"
locator: "Section 2.1; Section 2.3, Table 2; Section 2.5; Sections 3.1 and 3.2"
# Release
developer: Moonshot AI
released: "2025-07"
open-weights: true
license: Modified MIT
modalities: text
config: https://huggingface.co/moonshotai/Kimi-K2-Instruct/raw/main/config.json
# Size
parameters: 1.04e12
active-parameters: 3.26e10
layers: 61
width: 7168
ffn-width: 2048
head-dimension:
attention-heads: 64
key-value-heads: 64
vocabulary: 163840
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: false
# Feed-forward
activation: "[[SwiGLU]]"
experts: 384
active-experts: 8
shared-experts: 1
routing:
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 1.55e13
optimizer:
schedule: "[[Warmup-stable-decay]]"
batch-size: 67M tokens
precision: bf16
multi-token-prediction: false
data: "15.5T tokens across four domains, Web Text, Code, Mathematics and Knowledge, with knowledge text synthetically rephrased and mathematics text rewritten into a learning-note style."
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**Kimi K2** is Moonshot AI's open-weight mixture-of-experts transformer language model, with 1.04 trillion parameters of which 32.6 billion act on each token. It has 61 blocks, the first with a dense feed-forward layer and the other 60 routing each token to 8 of 384 experts beside one shared expert; every block uses multi-head latent attention with 64 heads, the model hidden dimension is 7168 and an expert hidden dimension is 2048. It was pretrained on 15.5 trillion tokens with **MuonClip**, which applies the orthogonalized-momentum step of [[Muon]] to each weight matrix and then rescales the query and key projections of any attention head whose largest attention logit exceeds a threshold $\tau$:

$$M_t = \mu M_{t-1} + G_t, \qquad U_t = \operatorname{NewtonSchulz}(M_t)\sqrt{\max(r,c)}\cdot 0.2, \qquad W_t = W_{t-1} - \eta\,(U_t + \lambda W_{t-1}),$$

where $W$ is a weight matrix with $r$ rows and $c$ columns, $G_t$ its gradient and $M_t$ its momentum buffer; after the update, for each attention head whose maximum logit $S_{\max}$ exceeds $\tau$, the head-specific query and key projections are multiplied by $\sqrt{\gamma}$ and the head-specific rotary query by $\gamma$, with $\gamma = \min(1, \tau / S_{\max})$. Post-training was supervised fine-tuning on a large instruction set, including synthetic agentic tool-use trajectories, followed by reinforcement learning with verifiable rewards and a self-critique rubric reward; the released Instruct model answers without extended reasoning, and the 4,096-token training window was extended to 128k with YaRN.

> [!notation]
> - $M_t$ — the momentum buffer of a weight matrix at training step $t$.
> - $G_t$ — the gradient of a weight matrix at training step $t$.
> - $U_t$ — the orthogonalized momentum of a weight matrix at training step $t$: its update direction.
> - $\mu$ — the momentum coefficient of the optimizer.
> - $r$, $c$ — the number of rows and the number of columns of a weight matrix.
> - $\operatorname{NewtonSchulz}$ — the Newton–Schulz iteration, which orthogonalizes a matrix.
> - $\tau$ — the threshold on the largest attention logit of one head.
> - $S_{\max}$ — the largest attention logit of one head over the tokens of a batch.
> - $\gamma$ — the clip factor of one head: the head-specific query and key projections are multiplied by $\sqrt{\gamma}$ and the head-specific rotary query by $\gamma$.

```quote
Kimi K2 is a 1.04 trillion-parameter Mixture-of-Experts (MoE) transformer model with 32 billion activated parameters. The architecture follows a similar design to DeepSeek-V3 [11] , employing Multi-head Latent Attention (MLA) [45] as the attention mechanism, with a model hidden dimension of 7168 and an MoE expert hidden dimension of 2048. Our scaling law analysis reveals that continued increases in sparsity yield substantial performance improvements, which motivated us to increase the number of experts to 384, compared to 256 in DeepSeek-V3. To reduce computational overhead during inference, we cut the number of attention heads to 64, as opposed to 128 in DeepSeek-V3.
```

## Remarks

- The numbers of the architecture are read from the published configuration file of the released weights and agree with the report: `num_hidden_layers` 61, `hidden_size` 7168, `moe_intermediate_size` 2048, `num_attention_heads` 64, `num_key_value_heads` 64, `vocab_size` 163840, `max_position_embeddings` 131072, `n_routed_experts` 384, `num_experts_per_tok` 8, `n_shared_experts` 1, `first_k_dense_replace` 1, `tie_word_embeddings` false and `num_nextn_predict_layers` 0. The model card rounds the vocabulary to 160K and the context length to 128K; the report gives 15.5T tokens and 1.04 trillion parameters, and Table 2 gives 32.6 billion activated parameters where the abstract rounds to 32 billion.
- The `ffn-width` is the width of one expert, 2048. The one dense layer has a feed-forward width of 18432, the configuration's `intermediate_size`, which the entry leaves out because the property records a single width.
- The configuration gives no single head dimension: `qk_nope_head_dim` 128, `qk_rope_head_dim` 64 and `v_head_dim` 128, and the model hidden dimension divided by the head count, 7168 / 64 = 112, is none of them. The entry leaves `head-dimension` empty.
- The entry leaves `norm-placement` and `connection` empty: the report calls the model a transformer and does not describe where its normalization stands or how its blocks are connected, and neither does the configuration. It also leaves `routing` empty: the report does not describe the router, and the configuration's `topk_method` is `noaux_tc` with `scoring_func` sigmoid, but it also sets `aux_loss_alpha` 0.001 and `seq_aux` true, so the entry does not claim the auxiliary-loss-free rule. The `normalization` is [[RMSNorm]] from the configuration's `rms_norm_eps`.
- The optimizer was MuonClip, which the report introduces in Section 2.1; the wiki has no entry for it and [[Muon]] is the entry it builds on, so `optimizer` is left empty rather than filled with Muon.
- Post-training was supervised fine-tuning on agentic data and then a joint reinforcement learning stage with the policy optimization algorithm of Kimi K1.5, verifiable rewards and a self-critique rubric reward. The wiki has no `rl-algorithm` entry for that algorithm and no entry for supervised fine-tuning that `post-training` can take, so the property is left empty and the body names both stages.
- The report writes the Muon update with `n` and `m` for the two dimensions of a weight matrix and a factor $\sqrt{\max(n,m)}\cdot 0.2$ that matches the RMS of an Adam update; the wiki's $n$ and $m$ are the number of examples and the width, so the entry writes $r$ and $c$, the numbers of rows and columns.
- The `precision` is bfloat16: the report stores the parameters in BF16 with an FP32 gradient accumulation buffer, and compresses some activations to FP8-E4M3 for storage only, with no FP8 in computation (Section 2.4.3). The `license` is from the [model card](https://huggingface.co/moonshotai/Kimi-K2-Instruct) of the released weights, and the `released` month is that of the report's first version, 2025-07-28, in which the checkpoints are released.
- The `schedule` is the WSD schedule of Section 2.5: a 500-step warmup, a constant learning rate of 2e-4 for the first 10T tokens and a cosine decay from 2e-4 to 2e-5 for the next 5.5T. The entry does not record the annealing and long-context stages, in which the learning rate decayed from 2e-5 to 7e-6 over 400 billion tokens at a 4k sequence length and 60 billion at 32k, before YaRN extended the context to 128k.
