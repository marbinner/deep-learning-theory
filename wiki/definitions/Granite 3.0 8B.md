---
type: definition
kind: object
family: trained-model
summary: "IBM's 8.1-billion-parameter open-weight dense decoder-only Transformer language model of October 2024, trained on 12 trillion tokens in two stages with grouped-query attention, RoPE, SwiGLU and RMSNorm."
axis: architecture
source: "[[Granite 3.0 Language Models]]"
locator: "Abstract; Sections 1, 2.1 and 4.2; Table 1"
# Release
developer: IBM
released: "2024-10-21"
open-weights: yes
license: Apache 2.0
modalities: text
config: https://huggingface.co/ibm-granite/granite-3.0-8b-base/raw/main/config.json
# Size
parameters: 8170835968
active-parameters: 8170835968
layers: 40
width: 4096
ffn-width: 12800
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 49152
context-length: 4096
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.2e13
optimizer: "[[AdamW]]"
schedule:
batch-size: "4M tokens"
precision:
multi-token-prediction:
data: "A two-stage mix of IBM-curated web text, code, academic, enterprise, book and mathematical data, synthetic data and publicly available permissive datasets in twelve languages (English, German, Spanish, French, Japanese, Portuguese, Arabic, Czech, Italian, Korean, Dutch and Chinese); stage 1 is 10 trillion tokens of mostly medium-quality data across these domains and stage 2 is 2 trillion tokens of a curated high-quality mix that adds multilingual and instruction data (report, Sections 1 and 3; model card)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Granite 3.0 8B** is IBM's open-weight, dense, decoder-only Transformer language model of October 2024, the larger of the two dense models of the Granite 3.0 family, trained from scratch on 12 trillion tokens in two stages of 10 and then 2 trillion tokens. It has 8,170,835,968 parameters in all, with 40 blocks of residual-stream width 4,096, and each feed-forward block has width 12,800 with the [[SwiGLU]] activation. Every block carries [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 128; positions are encoded by [[RoPE]], [[RMSNorm]] normalizes the input of each attention and feed-forward layer, and the blocks are joined by [[Residual connection|residual connections]]; the input and output embeddings share their weights. The configuration file of the released weights gives a vocabulary of 49,152 tokens and a context of 4,096 tokens, in agreement with the report's Table 1 and the model card on the depth, widths, head counts and activation, and with the report's Section 2.1 and the model card on the embedding tying. The report presents the model as built for enterprise use, with support of multilingual text and code, and it releases the pretrained base checkpoint separately from the instruct checkpoint that it post-trains from it. The parameter count is 8,170,835,968 in the repository's safetensors metadata for the released weights, which the report and the model card round to 8.1 billion.

```quote
Granite 3.0 includes 4 different models of varying sizes:
•Dense Models: 2B and 8B parameter models, trained on 12 trillion tokens in total.
[...]
Granite 3.0 2B and 8B dense models share a similar architecture as popular language models like Llama and our previous Granite Code models (Mishra et al., 2024), ensuring strong compatibility with open-source inference and fine-tuning pipelines. We use Grouped Query Attention (GQA; Ainslie et al. 2023) with 8 key-value heads to get a good balance between memory cost and model performance, and Rotary Position Embedding (RoPE; Su et al. 2024) to model the relative position between tokens. For the MLP layers, Granite 3.0 Dense models use SwiGLU as the activation function. Before each MLP and attention layer, we use RMSNorm to normalize the layer’s input. We also share parameters between the input embedding and the output linear transform.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which the entry links to under `config`; the report's Table 1 and the model card's table agree with them on the depth of 40 layers, the embedding size of 4096, the attention head size of 128, the 32 attention heads, the 8 key and value heads, the MLP hidden size of 12,800, the SwiGLU activation, the sequence length of 4096 and the RoPE positions. The configuration gives the vocabulary of 49,152 tokens and the `tie_word_embeddings` key; the tying of the input and output embeddings is also stated in words by the report in Section 2.1 and by the model card.
- The report gives the parameter count as 8.1B in Table 1 and the model card as 8.1B; the repository of the released weights reports 8,170,835,968 parameters in its safetensors metadata, and `parameters` is that exact count. The model is dense, so every parameter acts on a token and `active-parameters` is the same 8,170,835,968; the expert and routing properties are left empty because the 8B model has no mixture-of-experts layer.
- The two training stages are 10 trillion and 2 trillion tokens, which sum to the 12 trillion that Section 1, Table 1 and the model card give; `training-tokens` is the sum.
- Section 4.2 gives the optimizer as AdamW with first- and second-moment coefficients 0.9 and 0.95 and a weight decay of 0.1, and the learning rate as the power scheduler of Shen et al. (2024c) with an amplitude of 4, an exponent of -0.51, an upper learning rate of 0.02 and a linear warmup of 2500 iterations, and it gives a batch size of 4 million tokens for both stages. The wiki has no entry for the power scheduler and no entry that the `schedule` property can name, so `schedule` is left empty. The report states no number format of training, so `precision` is left empty too.
- The report does not state the training objective beyond calling the models decoder-only language models, so `multi-token-prediction` is left empty rather than read from the standard next-token form of the architecture.
- The release date of 21 October 2024, the Apache 2.0 licence, the text input and the repository `ibm-granite/granite-3.0-8b-base` are those of the model card, which the entry cites as [[Granite-3.0-8B-Base model card]]; the report gives the licence and the family but no release date.
- `post-training` is left empty because the entry is the pretrained base checkpoint. The report post-trains the separate instruct checkpoints by supervised fine-tuning and by alignment with PPO, BRAIn and best-of-N sampling (Section 5), and the wiki's `post-training` property takes an entry of the families `rl-algorithm` or `loss`; the report's pipeline is not the subject of this entry.
- The report states no head normalization of queries and keys, so `qk-norm` is left empty. It also gives no layer pattern, because all 40 layers have the same grouped-query attention and dense feed-forward block.
