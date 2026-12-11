---
type: definition
kind: object
family: trained-model
summary: "DeepSeek-AI's open-weight 16.4-billion-parameter mixture-of-experts language model, with 2 shared and 64 routed experts in 27 of its 28 blocks, trained on 2T tokens."
axis: architecture
source: "[[dai2024deepseekmoe]]"
locator: "Section 5.1.2"
# Release
developer: DeepSeek-AI
released: "2024-01"
open-weights: true
license: DeepSeek License Agreement
modalities: text
config: https://huggingface.co/deepseek-ai/deepseek-moe-16b-base/raw/main/config.json
# Size
parameters: 1.64e10
active-parameters: 2.8e9
layers: 28
width: 2048
ffn-width: 1408
head-dimension: 128
attention-heads: 16
key-value-heads: 16
vocabulary: 102400
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SiLU]]"
experts: 64
active-experts: 6
shared-experts: 2
routing: "[[DeepSeekMoE]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2e12
optimizer: "[[AdamW]]"
batch-size: 4.5K sequences, 18M tokens
data: A multilingual corpus of DeepSeek-AI, mainly English and Chinese, from web text, mathematical material, coding scripts, published literature and other textual material
# Post-training
review: draft
---

**DeepSeekMoE 16B** is DeepSeek-AI's open-weight decoder-only language model of approximately 16.4 billion parameters, a Transformer of 28 blocks whose feed-forward networks are mixtures of experts in all but the first: each of those 27 blocks holds 2 shared experts, which every token uses, and 64 routed experts, of which each token uses the 6 with the highest affinity, and in the released configuration each expert has an intermediate width of 1408, while the dense feed-forward network of the first block has 10944. For a token whose hidden state after attention is $u$, such a block returns

$$z = \sum_{i=1}^{2} \mathrm{FFN}_i(u) + \sum_{i=3}^{66} \gamma_i \, \mathrm{FFN}_i(u) + u,$$

with the gate and the affinity of each routed expert

$$\gamma_i = \begin{cases} s_i, & s_i \in \operatorname{Topk}\bigl(\{s_j\}_{j=3}^{66}, 6\bigr), \\ 0, & \text{otherwise}, \end{cases} \qquad s_i = \operatorname{softmax}_i\bigl(u^\top e_i\bigr),$$

where the two shared experts are experts 1 and 2, the 64 routed ones are experts 3 to 66, and each token is sent to the six routed experts with the highest affinity; the report gives [[Multi-head attention]] with 16 heads of dimension 128 in the blocks, and the released configuration and modelling file give [[RMSNorm]] before each sublayer, [[RoPE]] for positions, [[SiLU]] in the feed-forward networks and [[Residual connection|residual connections]]; the model was trained on 2T tokens with [[AdamW]] and a warmup-and-step-decay schedule.

> [!notation]
> - $z$ — the output hidden state of one token in a block, after the residual connection.
> - $u$ — the hidden state of the token after the attention module, the input of the mixture of experts.
> - $\gamma_i$ — the gate value of routed expert $i$: its affinity when the token is sent to it, and zero otherwise.
> - $s_i$ — the affinity of the token for routed expert $i$.
> - $e_i$ — the vector of the router for routed expert $i$. The source writes `e_i^l` for the centroid of the expert in layer $l$.
> - $\mathrm{FFN}_i$ — the $i$-th expert, a feed-forward network of its own: experts $1$ and $2$ are shared and experts $3$ to $66$ are routed.
> - $\operatorname{Topk}$ — the operator that keeps the largest entries of a set: $\operatorname{Topk}(\{s_j\}_{j=3}^{66}, 6)$ is the set of the six largest affinities.

```quote
For DeepSeekMoE 16B, we set the number of Transformer layers to 28 and the hidden dimension to 2048. We employ the multi-head attention mechanism with a total of 16 attention heads, where each head has a dimension of 128. As for initialization, all learnable parameters are randomly initialized with a standard deviation of 0.006. We substitute all FFNs except for the first layer with MoE layers, since we observe that the load balance status converges especially slower for the first layer. Each MoE layer consists of 2 shared experts and 64 routed experts, where each expert is 0.25 times the size of a standard FFN. Each token will be routed to these 2 shared experts and 6 out of 64 routed experts. [...] Under our configuration, DeepSeekMoE 16B has approximately 16.4B total parameters, with the number of activated parameters around 2.8B.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with the report on the depth, the width, the 16 attention heads and the 6 active routed experts out of 64; it adds the 16 key and value heads, the 102,400-token vocabulary (the report says 100K), the context length of 4096 tokens, the untied input and output embeddings, and the intermediate widths of 10944 for the dense block and 1408 for an expert.
- The report's Section 5.1.2 names the depth, the width, the multi-head attention with 16 heads of dimension 128, the 2 shared and 64 routed experts and the training, and does not name the normalization, the position encoding, the activation or where the normalization stands. Those are the released configuration's and modelling file's: the configuration gives `rms_norm_eps`, `rope_theta` and `hidden_act: silu`, and the modelling file places RMSNorm before the attention module and before the feed-forward block, with the residual added after each.
- The report gives each expert as 0.25 times the size of a standard feed-forward network and does not print the width of that network or identify it with the 10944-wide dense block. The released configuration gives an expert width of 1408 and a dense-block width of 10944; 1408 is not 0.25 of 10944, so the two widths do not measure the report's ratio, and this entry reports them as the configuration gives them.
- The first block has a dense feed-forward network, so `dense-layers` is one; the other 27 blocks are mixtures of experts, as the report says. The two shared experts act through one feed-forward network of twice the expert width in the released code.
- The released code computes each feed-forward block as a gated unit, with the [[SiLU]] of one projection multiplied by a second projection before the output projection, so `hidden_act` names the SiLU gate; the entry links the activation and not a gated unit of its own.
- The schedule is a linear warmup over the first 2,000 steps followed by a step decay, the learning rate multiplied by 0.316 at 80% and again at 90% of the steps, with a maximum of $4.2 \times 10^{-4}$; the catalogue has no entry for this combined schedule, and [[Step decay]] describes the decay alone.
- The report gives a batch of 4.5K sequences of at most 4K tokens, 18M tokens, and 106,449 steps for 2T tokens. It does not state the number format of training; the released weights are in bfloat16.
- The report describes the corpus as sampled from a large-scale multilingual corpus of DeepSeek-AI, mainly English and Chinese, covering web text, mathematical material, coding scripts, published literature and other textual material, with 2T tokens drawn for this model.
- Supervised fine-tuning on 1.4M examples for 8 epochs turns this model into DeepSeekMoE Chat 16B, a separate model; the entry leaves `post-training` empty for the base model.
