---
type: definition
kind: object
family: trained-model
summary: "The Swiss AI Initiative's 8-billion-parameter dense decoder-only language model of September 2025, trained on 15T tokens and released with open weights."
axis: architecture
source: "[[apertus2025democratizing]]"
locator: "Section 2.1, Table 1"
# Release
developer: Swiss AI Initiative
released: "2025-09"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/swiss-ai/Apertus-8B-Instruct-2509/raw/main/config.json
# Size
parameters: 8.05e9
layers: 32
width: 4096
ffn-width: 21504
attention-heads: 32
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
batch-size: 4.2M to 8.4M tokens
precision: bf16
multi-token-prediction:
data: FineWeb-2 and English web crawls, DCLM-Edu, StarCoderData, FineMath and MegaMath, in 1811 languages
# Post-training
reasoning-mode:
distilled-from:
review: draft
---

**Apertus 8B** is a dense decoder-only Transformer language model with 8 billion parameters, pretrained on 15T tokens and released with open weights by the Swiss AI Initiative. Its 32 blocks each hold [[Grouped-query attention]] with 32 query heads and 8 key and value heads, and a feed-forward block of width 21504, under pre-normalization with [[RMSNorm]], QK-norm, rotary position embeddings and untied input and output embeddings. Its feed-forward blocks use the xIELU activation, an extension of the Squared ReLU to handle negative inputs, with two trainable scalars per layer:

$$\mathrm{xIELU}(z) = \begin{cases} \alpha_p z^2 + 0.5 z & \text{if } z > 0, \\ \alpha_n (\mathrm{e}^{z} - 1) - \alpha_n z + 0.5 z & \text{if } z \le 0, \end{cases}$$

and it was trained with the [[AdEMAMix]] optimizer and the [[Warmup-stable-decay]] schedule, on 15T tokens of openly available text in 1811 languages. Its post-training is supervised fine-tuning on a mixture of about 3.8 million examples, followed by alignment with length-normalized QRPO (Quantile Reward Policy Optimization), the alignment method the report adopts.

> [!notation]
> - $\mathrm{xIELU}$ — the activation function of the feed-forward blocks of the model.
> - $z$ — the input to the activation function.
> - $\alpha$ — the trainable scalar of the activation, one pair per layer: $\alpha_p$ weights the square of a positive input and $\alpha_n$ the exponential of a negative one.
> - $h$ — the width of the context window for hashing in the Goldfish loss of the pretraining objective, the 50 tokens of the remark below.

```quote
Overview. The Apertus architecture is a dense decoder-only Transformer (Vaswani et al., 2017; Radford et al., 2018). The basic architecture consists of a deep stack of Transformer blocks. Each block contains a multi-head self-attention mechanism, followed by a feed-forward network (MLP), with residual connections and normalization applied around each sublayer. We adapt this architecture across two scales: [...] Apertus 8B, with 32 layers and 32 parallel attention heads. [...] The main characteristics and hyperparameters of the models are listed in Table 1. Besides established modifications to the original Transformer, such as grouped-query attention (GQA), RoPE, and RMSNorm, we improve the architecture efficiency through the use of QK-Norms (Henry et al., 2020; Dehghani et al., 2023) and the activation function xIELU (Huang and Schlag, 2025).
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the depth, the width, the feed-forward width, the query and key-value heads and the context length, and it gives the vocabulary of 131,072 tokens and the untied input and output embeddings, which Table 1 does not list.
- The report describes the model as a dense decoder-only Transformer and says that sparsely-gated Mixture-of-Experts layers of [[Sparsely-gated mixture of experts]] were investigated but not derisked in time for pretraining. The model is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and every block holds the same token mixer, so `layer-pattern` is empty too.
- The report gives no head dimension; the configuration's width of 4096 over 32 query heads gives 128.
- The report writes the activation as `xIELU(x)` with `α_p` and `α_n` for the two scalars, and the long-context extension raises the rotary base from 500,000 to 12,000,000 with an NTK-aware scaling factor of 8; the configuration of the released weights records the raised base as `rope_theta` and the scaling as `rope_scaling` of type `llama3` with factor 8. The entry has no entry of the catalogue for xIELU, so `activation` is left empty and the activation is written out here.
- The pretraining objective is the Goldfish loss in place of the cross-entropy: the report identifies an optimal configuration of a 2% token masking rate ($k=50$) and a 50-token context window for hashing ($h=50$), which suppresses verbatim memorization. The entry has no entry of the catalogue for the Goldfish loss, so the body does not name it; the report also says the FP8 experiment of the later stages was rolled back and the run continued in BF16 (Appendix D).
- The report gives 8 billion parameters and the safetensors index of the released weights counts 8,053,338,176, about 8.05 billion, which is what `parameters` records; the model card gives no parameter count beyond the name. The report gives 15T tokens, which the entry records as $1.5\times 10^{13}$; the 8B model skipped Stage 2 of the curriculum and its Stage 1 ran until 7T tokens (Section 3.3), and its global batch size rose from 4.2M to 8.4M tokens at 8T tokens (Table 2).
- The post-training is supervised fine-tuning on a mixture of about 3.8 million examples followed by alignment with the length-normalized QRPO algorithm ($\beta_{\mathrm{KL}}=5$); the catalogue has no entry of the families `rl-algorithm` or `loss` for either supervised fine-tuning or QRPO, as the Phi-3-mini and SmolLM3-3B entries record for their own methods, so `post-training` is left empty and both are named here. The report finds that QRPO and DPO achieve similar results for the 8B model, while QRPO outperforms DPO in the 70B model (Section 4.3).
- `reasoning-mode` is left empty: the report and the model card describe no reasoning mode for this model. The chat template of the released weights carries a `Deliberation` flag with an `enable_thinking` switch, but the report describes no thinking mode, and no source says that the flag selects a reasoning mode, so the property is left as not stated rather than read a switchable mode into it.
- `distilled-from` is left empty: no source says the model was distilled. The base model named in the model card, `swiss-ai/Apertus-8B-2509`, is the pretrained checkpoint of the same model, not another model.
- `multi-token-prediction` is left empty: no source says the model was trained to predict more than the next token. The `precision` property is the model card's bfloat16, which matches the report's account of training continuing in BF16 after the FP8 rollback. The licence is the `license` field of the model card, Apache 2.0; `released` is the month the weights went out, the report being of September 2025.