---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 671-billion-parameter mixture-of-experts language model of December 2024, with 37 billion active parameters, open weights and a context of 128K tokens."
axis: architecture
source: "[[deepseekai2024technical]]"
locator: "Abstract, Section 4.2"
# Release
developer: DeepSeek-AI
released: "2024-12"
open-weights: true
license: DeepSeek License Agreement
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-V3/raw/main/config.json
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
layer-pattern: MLA in all 61 layers
positional-encoding: "[[RoPE]]"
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
# Pretraining
training-tokens: 1.48e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: 3072 to 15360 (the report gives no unit)
precision: [fp8, bf16]
multi-token-prediction: true
data: 14.8T tokens of multilingual text, English and Chinese the majority, with a raised share of mathematics and programming and fill-in-the-middle at a rate of 0.1
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: none
distilled-from: "[[DeepSeek-R1]]"
review: draft
---

**DeepSeek-V3** is a mixture-of-experts Transformer language model with 671 billion parameters, of which 37 billion act on each token, pretrained on 14.8 trillion tokens and post-trained by supervised fine-tuning and reinforcement learning. Its 61 blocks of width 7168 use [[Multi-head latent attention]], which compresses the keys and values of a token into a latent vector of dimension 512 and its queries into one of dimension 1536, with [[RoPE]] on a decoupled key and query of dimension 64. All but the first three blocks replace the feed-forward network with a [[DeepSeekMoE]] layer of one shared expert and 256 routed experts of width 2048, of which 8 act on each token, and the router selects the experts with a per-expert bias that is adjusted during training to balance the load, the [[Auxiliary-loss-free load balancing]] strategy. The model is trained with the [[AdamW]] optimizer, a warmup–constant–cosine schedule and FP8 mixed precision, with a multi-token prediction objective, and its reasoning is distilled from [[DeepSeek-R1]].

```quote
We present DeepSeek-V3, a strong Mixture-of-Experts (MoE) language model with 671B total parameters with 37B activated for each token. To achieve efficient inference and cost-effective training, DeepSeek-V3 adopts Multi-head Latent Attention (MLA) and DeepSeekMoE architectures, which were thoroughly validated in DeepSeek-V2. Furthermore, DeepSeek-V3 pioneers an auxiliary-loss-free strategy for load balancing and sets a multi-token prediction training objective for stronger performance. We pre-train DeepSeek-V3 on 14.8 trillion diverse and high-quality tokens, followed by Supervised Fine-Tuning and Reinforcement Learning stages to fully harness its capabilities.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Section 4.2 of the report on the depth of 61, the width of 7168, the 128 attention heads of dimension 128, the 1 shared and 256 routed experts of width 2048 with 8 activated per token, and the three dense feed-forward layers. It gives the vocabulary of 129,280 tokens and the untied input and output embeddings, where the report says "128K tokens" and does not state the tying.
- The report gives 671 billion parameters. The model card of the released weights says the repository holds 685 billion, the 671 billion of the main model and 14 billion of the multi-token prediction module.
- The 128 key-value heads are those of the configuration; in [[Multi-head latent attention]] the keys and values of all heads are recovered from a shared latent vector of dimension 512, so the cache holds the latent and the decoupled key rather than one key and value per head.
- The head dimension is the report's per-head dimension of 128, the width of the non-rotary part of a query and a key. The decoupled query and key that carry [[RoPE]] have a further 64 dimensions, so a key is 192 wide in all.
- The feed-forward width is the intermediate width of one expert, 2048. The dense feed-forward blocks of the first three layers have width 18432.
- The feed-forward activation is the SwiGLU operator; its gate is SiLU, which the configuration file gives as `hidden_act`.
- The model card gives a context of 128K tokens, which the report reaches by extending from 4K to 32K and then to 128K with YaRN. The configuration file sets the maximum position embedding to 163,840, the original 4096 scaled by the YaRN factor of 40.
- The report does not state where the normalization layers stand relative to the blocks, so the entry leaves `norm-placement` empty. It also does not state a QK-norm.
- The training is FP8 mixed precision: the matrix multiplications are in FP8, several operators are kept in BF16 or FP32, and the master weights and gradients are held in FP32.
- The report gives the batch size as a number, rising from 3072 to 15360, without its unit; the entry keeps the report's words.
- The schedule is a linear warmup over 2,000 steps to $2.2 \times 10^{-4}$, a constant phase to 10 trillion tokens, a cosine decay to $2.2 \times 10^{-5}$ over 4.3 trillion tokens, and two constant tails of $2.2 \times 10^{-5}$ and $7.3 \times 10^{-6}$ over the last 500 billion tokens.
- The post-training is supervised fine-tuning on 1.5 million instances, followed by reinforcement learning with [[Group relative policy optimization]] and rule-based and model-based reward models. The entry has no entry of the catalogue for supervised fine-tuning to name.
