---
type: definition
kind: object
family: trained-model
summary: "The Swiss AI Initiative's 70-billion-parameter dense decoder-only language model of September 2025, trained on 15T tokens and released with open weights."
axis: architecture
source: "[[apertus2025democratizing]]"
locator: "Section 2.1, Table 1"
# Release
developer: Swiss AI Initiative
released: "2025-09"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/swiss-ai/Apertus-70B-2509/raw/main/config.json
# Size
parameters: 7.0e10
layers: 80
width: 8192
ffn-width: 43008
attention-heads: 64
key-value-heads: 8
vocabulary: 131072
context-length: 65536
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.5e13
optimizer: "[[AdEMAMix]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: 8.4M to 16.8M tokens
precision: bf16
multi-token-prediction: false
data: FineWeb-2 and English web crawls, DCLM-Edu, StarCoderData, FineMath and MegaMath, in 1811 languages
review: draft
---

**Apertus 70B** is a dense decoder-only Transformer language model with 70 billion parameters, pretrained on 15T tokens and released with open weights by the Swiss AI Initiative. Its 80 blocks each hold grouped-query attention, with 64 query heads and 8 key and value heads, and a feed-forward block of width 43008, under pre-normalization with [[RMSNorm]], QK-norm, rotary position embeddings and untied input and output embeddings. Its feed-forward blocks use the xIELU activation, a squared rectifier for positive inputs and a shifted exponential for negative ones, with two trainable scalars per layer:

$$\mathrm{xIELU}(z) = \begin{cases} \alpha_p z^2 + 0.5 z & \text{if } z > 0, \\ \alpha_n (\mathrm{e}^{z} - 1) - \alpha_n z + 0.5 z & \text{if } z \le 0, \end{cases}$$

and it was trained with the [[AdEMAMix]] optimizer and the [[Warmup-stable-decay]] schedule, on 15T tokens of openly available text in 1811 languages.

> [!notation]
> - $\mathrm{xIELU}$ — the activation function of the feed-forward blocks of the model.
> - $z$ — the input to the activation function.
> - $\alpha$ — the trainable scalar of the activation, one pair per layer: $\alpha_p$ weights the square of a positive input and $\alpha_n$ the exponential of a negative one.

```quote
Overview. The Apertus architecture is a dense decoder-only Transformer (Vaswani et al., 2017; Radford et al., 2018). The basic architecture consists of a deep stack of Transformer blocks. Each block contains a multi-head self-attention mechanism, followed by a feed-forward network (MLP), with residual connections and normalization applied around each sublayer. [...] The main characteristics and hyperparameters of the models are listed in Table 1. Besides established modifications to the original Transformer, such as grouped-query attention (GQA), RoPE, and RMSNorm, we improve the architecture efficiency through the use of QK-Norms (Henry et al., 2020; Dehghani et al., 2023) and the activation function xIELU (Huang and Schlag, 2025).
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the depth, the width, the feed-forward width, the query and key-value heads and the context length, and it gives the vocabulary of 131,072 tokens and the untied input and output embeddings, which Table 1 does not list.
- The model has no routed experts: the feed-forward block of every layer is dense, and the report says that sparsely gated mixture-of-experts layers were considered but not used. Every parameter therefore acts on every token, and the entry leaves `active-parameters` to the 70 billion of `parameters` rather than repeat it.
- The report gives no head dimension; the configuration's width of 8192 over 64 query heads gives 128.
- The report writes the activation as `xIELU(x)` with `α_p` and `α_n` for the two scalars, and the long-context extension raises the rotary base from 500,000 to 12,000,000 with an NTK-aware scaling factor of 8.
- The report gives 70 billion parameters; the model card of the released weights counts 71 billion, and the configuration gives about 70.6 billion, the feed-forward block of an ungated activation having two matrices where a gated one has three.
