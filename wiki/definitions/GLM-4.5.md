---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's open-weight mixture-of-experts language model of July 2025, with 355 billion parameters in all and 32 billion active, and thinking and direct-answer modes."
axis: architecture
source: "[[glm2025agentic]]"
locator: "Section 2.1; Table 1"
# Release
developer: Zhipu AI
released: "2025-07"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/zai-org/GLM-4.5/raw/main/config.json
# Size
parameters: 3.55e11
active-parameters: 3.2e10
layers: 92
width: 5120
ffn-width: 1536
head-dimension: 128
attention-heads: 96
key-value-heads: 8
vocabulary: 151552
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 160
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2.3e13
optimizer: "[[Muon]]"
schedule: "[[Cosine decay]]"
batch-size: 16M to 64M tokens
multi-token-prediction: true
data: Webpages, social media, books, papers and code repositories, in English and Chinese, with multilingual documents from crawled webpages and FineWeb-2
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**GLM-4.5** is Zhipu AI's open-weight mixture-of-experts language model, the first of the GLM series to use a mixture of experts, with 355 billion parameters in all and 32 billion that act on one token. The report makes it narrower and deeper than DeepSeek-V3 and Kimi K2: 92 blocks of width 5120, three of them with a dense feed-forward block of width 12288 and the other 89 with 160 routed experts of width 1536 each, of which 8 act on a token and 1 further expert is shared by every token. Each block has 96 query heads of dimension 128 and 8 key and value heads, grouped-query attention with partial rotary position embeddings, and QK-norm on the queries and keys. The released implementation puts an RMSNorm before the attention and before the feed-forward block. One further block, a multi-token-prediction layer, supports speculative decoding and stands outside the 92. It was pretrained on 23T tokens with the Muon optimizer and a cosine-decayed learning rate, and post-trained in two stages, first experts for reasoning, agentic tasks and chat by supervised fine-tuning and reinforcement learning and then one model distilled from them, so that it answers either after a long chain of thought or directly.

```quote
In the GLM-4.5 series, we adopt the MoE architecture, which improves the computational efficiency of both training and inference. We employ loss-free balance routing [40] and sigmoid gates for MoE layers [23]. Different from DeepSeek-V3 [23] and Kimi K2 [34], we reduce the width (hidden dimension and number of routed experts) of the model and increase its height (number of layers), as we found that deeper models exhibited better reasoning capacity. In the self-attention component, we employ Grouped-Query Attention with partial RoPE. Furthermore, we utilize 2.5 times more attention heads (96 heads for a 5120 hidden dimension). Counterintuitively, while this increased head count does not improve training loss compared to models with fewer heads, it consistently improves performance on reasoning benchmarks such as MMLU and BBH. We also incorporate QK-Norm [15] to stabilize the range of attention logits. For both GLM-4.5 and GLM-4.5-Air, we add an MoE layer as the MTP (Multi-Token Prediction) layer [12] to support speculative decoding during inference.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the 3 dense and 89 mixture-of-experts blocks, the hidden size, the two feed-forward widths, the head dimension, the 96 query heads and 8 key and value heads, the 160 routed experts, the 8 that act on a token and the one shared expert, and QK-norm, and it gives what Table 1 does not: a vocabulary of 151,552 tokens, untied input and output embeddings, a context of 131,072 tokens, and a partial rotary factor of 0.5, so that half of each head's 128 dimensions are rotated.
- `layers` is the 92 transformer blocks of the configuration's `num_hidden_layers`. The multi-token-prediction layer is the configuration's `num_nextn_predict_layers` of 1 and is not among the 92.
- `ffn-width` is the width of one expert, the configuration's `moe_intermediate_size` of 1536. The dense feed-forward block of the first three layers has the configuration's `intermediate_size` of 12288, which Table 1 calls the dense intermediate dimension.
- The report counts 355 billion parameters including the multi-token-prediction layers but excluding the word embeddings and the output layer (Table 1). The safetensors record of the model card counts 358,337,791,296 parameters, 358,337,776,896 of them in bfloat16 and 14,400 in float32, which include the embeddings and the output layer, and the page of the model card shows that as 358B.
- The report does not name the activation function of the feed-forward blocks, say where the normalization stands or describe the residual connections. The configuration gives `hidden_act` as silu, and the released implementation applies it to the gate of a three-matrix block, which is the gated linear unit of [[SwiGLU]], in the dense blocks and in the experts alike. The same implementation normalizes the input of the attention and of the feed-forward block, so the normalization stands before each sub-block, and adds the output of each sub-block to its input.
- Every block uses the same token mixer, grouped-query attention, so `layer-pattern` is left empty: the layers do not alternate. What alternates is the feed-forward block, dense in the first three layers and a mixture of experts after them.
- The routing is loss-free load balancing with sigmoid gates, as the report says, and the report also applies a sequence-level balance loss of weight 0.0001 "to avoid extreme imbalance within any single sequence", beside the bias.
- The context length was 4,096 during pretraining and was raised to 32,768 and then to 131,072 in mid-training, with the rotary base frequency raised from 10,000 to 1,000,000 at 32,768.
- Pretraining used the Muon optimizer for every parameter except the word embeddings, the biases and the RMSNorm weights, with Newton-Schulz steps 5, momentum 0.95 and the update RMS scaled to 0.2. The learning rate rose to $2.5 \times 10^{-4}$ in a warm-up and decayed to $2.5 \times 10^{-5}$ by the end of mid-training, and the batch size rose from 16M to 64M tokens over the first 500B tokens. Weight decay was 0.1 and there was no dropout.
- The report gives no precision for pre-training: the only statement of number formats is that the reinforcement-learning infrastructure supports BF16 for training and FP8 for inference, and the released checkpoints are in bfloat16.
- `released` is the month the weights were published, from the date the repository of the released weights was created; the report is dated 2025-08-08. The model card of the released weights gives the MIT licence.
- The report describes a second model, GLM-4.5-Air, with 106 billion parameters of which 12 billion are active and 128 experts; it is a separate entry of the catalogue.
