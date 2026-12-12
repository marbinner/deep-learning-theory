---
type: definition
kind: object
family: trained-model
summary: "The Mamba language model the paper calls Mamba-3B in its abstract and Mamba-2.8B in Table 1: 2.77 billion parameters, attention-free, pretrained on 300B tokens of the Pile; architecture numbers come from the released weights' configuration."
axis: architecture
source: "[[gu2023mamba]]"
locator: "Sections 3.4 and 4.2; Table 1 and Table 4; Appendices E.2.1 and E.2.3"
# Release
developer: "Carnegie Mellon University and Princeton University (Gu and Dao)"
released: "2023-12"
open-weights: yes
license: "Apache 2.0"
modalities: text
config: https://huggingface.co/state-spaces/mamba-2.8b/raw/main/config.json
# Size
parameters: 2768345600
active-parameters: 2768345600
layers: 64
width: 2560
ffn-width: 5120
head-dimension:
attention-heads:
key-value-heads:
vocabulary: 50277
context-length: 2048
tied-embeddings:
# Attention
token-mixer: "[[Mamba]]"
layer-pattern: "Mamba in every block"
positional-encoding:
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 3e11
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size:
precision:
multi-token-prediction:
data: "The Pile, with the GPT-NeoX tokenizer"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Mamba-2.8B** is the language model that Gu and Dao's Mamba paper calls its Mamba-3B model in its abstract and lists as Mamba-2.8B in its Table 1: a decoder-only autoregressive language model of 2,768,345,600 parameters built purely on the [[Mamba]] architecture, with no attention and no separate feed-forward block. Its token mixer is the selective state-space recurrence in each of its 64 blocks of width 2560; the paper describes the block as combining the H3 block with the MLP block (Section 3.4): the block expands the model dimension by the factor $E = 2$ of the paper, the selective SSM stands in the main branch, and the gate replaces the first multiplicative gate of the MLP block with the [[SiLU]] activation (the paper's Figure 3), the released implementation also putting a short depthwise convolution on the SSM branch. What is particular about it, from the paper, is that it is an attention-free model that reaches Transformer quality: it was pretrained on 300 billion tokens of [[The Pile]] with the GPT-NeoX tokenizer and a context of 2048 tokens, and in zero-shot evaluation it is best-in-class among the open models of its size on every task of Table 1 of the paper, generally matching baselines at twice the model size. The released weights hold 2,768,345,600 parameters, and every one of them acts on every token, so the active count equals the total; the numbers of the architecture are those of the published configuration file of the released weights, which gives the depth (64, `n_layer`), the width (2560, `d_model`) and the vocabulary (50277, `vocab_size`).

```quote
We integrate these selective SSMs into a simplified end-to-end neural network architecture without attention or even MLP blocks (Mamba). [...] We simplify this architecture by combining these two components into one, which is stacked homogenously (Figure 3). [...] We repeat this block, interleaved with standard normalization and residual connections, to form the Mamba architecture. We always fix to $E=2$ in our experiments and use two stacks of the block to match the $12D^{2}$ parameters of a Transformer’s interleaved MHA (multi-head attention) and MLP blocks.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, `https://huggingface.co/state-spaces/mamba-2.8b/raw/main/config.json`, which gives the depth (`n_layer`: 64), the width (`d_model`: 2560) and the vocabulary (`vocab_size`: 50277); the paper does not tabulate the architecture of the 2.8B model — its Table 4 lists only the sizes of the scaling experiments, up to 1.3B — so every number comes from the configuration. The feed-forward width is read from the paper: the block expands the model dimension by $E = 2$ (Section 3.4), which at width 2560 gives the 5120 of the block's two projected vectors. The released weights hold 2,768,345,600 parameters in float32, as the Hugging Face repository's file index states; the paper calls the model Mamba-2.8B and its abstract its Mamba-3B model.
- The model has no attention layers, so `head-dimension`, `attention-heads` and `key-value-heads` are left empty: the source states nothing for them, and the model has no queries, keys or values. `positional-encoding` is left empty: the Mamba block carries no positional encoding of its own and no source states one for this model. `qk-norm` is left empty: the model has no queries or keys. `norm-placement` is left empty: the paper interleaves the blocks with normalization and residual connections (Section 3.4) and states no pre or post position. The normalization is [[RMSNorm]]: the configuration of the released weights has `rms_norm: true`. The paper's improved training recipe, used by the scaling-law models of Appendix E.2.1, lists "RMSNorm instead of LayerNorm", and its Mamba entry says "The standard Mamba architecture, with the improved training recipe"; Appendix E.2.3, which describes the downstream models of Table 1, says only that the procedure is the scaling-law protocol extended to 300B tokens with the GPT-NeoX tokenizer, so the paper does not state the normalization of the released 2.8B weights, and the configuration is the source of this property. Section 3.4's LayerNorm is the choice of the paper's general description of the block.
- The token mixer is [[Mamba]], the selective state-space layer of the same paper, whose block the entry describes; the activation is the [[SiLU]] of the gated branch of the block (Section 3.4), and the blocks are connected by residual connections interleaved with normalization.
- `tied-embeddings` is left empty: neither the paper nor the configuration file states whether the input embedding and the output layer share their weights.
- The training numbers are those of Sections 4.2 and E.2 of the paper for the language-model experiments: the standard Mamba architecture with the improved training recipe — [[AdamW]] with gradient clip value 1.0, weight decay 0.1, no dropout, and linear learning-rate warmup with cosine decay — trained on [[The Pile]]. The downstream-evaluation models were trained with the GPT-NeoX tokenizer instead of the GPT-2 tokenizer of the scaling experiments, extended to 300B tokens. `batch-size` is left empty: the paper gives a batch size of 1M tokens only for the 1.3B model of that protocol (Appendix E.2.3) and states none for the 2.8B model. `training-tokens` records the 300B of the caption of Table 1 and of Section 4.2.2; the paper's own name for the model is Mamba-2.8B, and its abstract calls the largest model its Mamba-3B model.
- `precision` is left empty: the paper states no training precision for these models; the configuration's `residual_in_fp32` is true, which says that the residual stream is kept in float32, and the released weights are float32, but neither states the precision of training. `multi-token-prediction` is left empty: the paper trains the model by next-token prediction and states no multi-token objective.
- The model has no routed experts: every parameter acts on every token, so `active-parameters` equals `parameters`, and `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. `post-training`, `reasoning-mode` and `distilled-from` are left empty: the paper releases the pretrained base model and describes no post-training, reasoning mode or distillation of it.
- The weights were released under the Apache 2.0 licence as `state-spaces/mamba-2.8b` on Hugging Face, with the paper; the repository's creation date, 3 December 2023, is what `released` records, and the paper itself went up on arXiv that month. The paper's code and checkpoints are open-sourced at `https://github.com/state-spaces/mamba` (the introduction).
