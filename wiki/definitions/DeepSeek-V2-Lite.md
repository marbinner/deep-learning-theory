---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 15.7-billion-parameter mixture-of-experts language model of May 2024, with multi-head latent attention and DeepSeekMoE, released with open weights."
axis: architecture
source: "[[deepseek2024deepseek]]"
locator: "Appendix B.1"
# Release
developer: DeepSeek-AI
released: "2024-05-16"
open-weights: true
license: DeepSeek Model License
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-V2-Lite/raw/main/config.json
# Size
parameters: 15.7e9
active-parameters: 2.4e9
layers: 27
width: 2048
ffn-width: 1408
head-dimension: 128
attention-heads: 16
vocabulary: 102400
context-length: 163840
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
# Feed-forward
activation: "[[SiLU]]"
experts: 64
active-experts: 6
shared-experts: 2
routing: "[[DeepSeekMoE]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 5.7e12
optimizer: "[[AdamW]]"
schedule: "[[Step decay]]"
batch-size: 4608 sequences
data: The DeepSeek-V2 pre-training corpus, a high-quality multi-source text corpus with more Chinese data than DeepSeek 67B's and no supervised fine-tuning data
review: draft
---

**DeepSeek-V2-Lite** is a mixture-of-experts language model in the Transformer architecture, released by DeepSeek-AI with open weights. Its 27 blocks have a hidden size of 2048 and use [[Multi-head latent attention]] with 16 query heads of dimension 128, a key-value compression dimension of 512 and a decoupled query and key dimension of 64 per head, with rotary position embeddings, which the released configuration scales with YaRN for long context. All but the first feed-forward block are [[DeepSeekMoE]] layers with 2 shared experts and 64 routed experts of intermediate width 1408, of which 6 act on each token; the first is a dense block of intermediate width 10944. The model has 15.7 billion parameters in all, of which 2.4 billion act on one token. It was trained from scratch on 5.7 trillion tokens of the DeepSeek-V2 corpus with [[AdamW]], a linear warmup followed by [[Step decay]], a maximum learning rate of $4.2 \times 10^{-4}$ and a constant batch of 4608 sequences, and a chat variant was then produced by long-context extension and supervised fine-tuning.

```quote
DeepSeek-V2-Lite has 27 layers and a hidden dimension of 2048.
It also employs MLA and has 16 attention heads, where each head has a dimension of 128.
Its KV compression dimension is 512, but slightly different from DeepSeek-V2, it does not compress the queries.
For the decoupled queries and key, it has a per-head dimension of 64.
DeepSeek-V2-Lite also employs DeepSeekMoE, and all FFNs except for the first layer are replaced with MoE layers.
Each MoE layer consists of 2 shared experts and 64 routed experts, where the intermediate hidden dimension of each expert is 1408.
Among the routed experts, 6 experts will be activated for each token.
Under this configuration, DeepSeek-V2-Lite comprises 15.7B total parameters, of which 2.4B are activated for each token.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Appendix B of the report on the depth, the width, the query heads, the head dimension, the key-value compression, the number of experts and the width of one expert. Where it differs, this entry follows the configuration, which describes the released weights: the configuration sets the vocabulary to 102400 tokens and the longest position to 163840, whereas the report gives a vocabulary of about 100K and both the report and the model card give a context length of 32K. The configuration reaches 163840 with YaRN from an original 4096.
- The report gives the total parameters as 15.7B and the model card as 16B; this entry uses the report's 15.7B. The configuration does not count them.
- The feed-forward width is that of one routed expert, 1408. The dense first block has an intermediate width of 10944, and the first layer is the only one with a dense feed-forward block.
- The configuration's `num_key_value_heads` field is 16, but MLA has no separate per-head keys and values: it compresses them into a latent vector of dimension 512, and caches that vector together with the decoupled key of dimension 64, as the report says. The entry therefore leaves `key-value-heads` empty.
- The training details are those of Appendix B of the report: AdamW with `beta_1 = 0.9`, `beta_2 = 0.95` and `weight_decay = 0.1`, a linear warmup over the first 2K steps, the learning rate multiplied by 0.316 after about 80% and again after about 90% of the tokens, and a constant batch size of 4608 sequences. The report does not state the training precision or where the normalization layers stand relative to the blocks, so those properties are left empty.
