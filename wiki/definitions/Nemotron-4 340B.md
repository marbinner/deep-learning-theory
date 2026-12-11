---
type: definition
kind: object
family: trained-model
summary: "NVIDIA's family of three open-weight decoder-only language models of June 2024, trained on 9 trillion tokens and aligned by supervised fine-tuning, DPO and reward-aware preference optimization."
axis: architecture
source: "[[nvidia2024nemotron]]"
locator: "Section 2.2, Table 1"
# Release
developer: NVIDIA
released: "2024-06"
open-weights: true
license: "NVIDIA Open Model License Agreement"
modalities: text
config: https://huggingface.co/nvidia/Nemotron-4-340B-Base/raw/main/model_config.yaml
# Size
parameters: 3.41e11
active-parameters:
layers: 96
width: 18432
ffn-width: 73728
head-dimension:
attention-heads: 96
key-value-heads: 8
vocabulary: 256000
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[Squared ReLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 9e12
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "2304 sequences (9.44 M tokens)"
precision: bf16
multi-token-prediction:
data: "English natural language (70%), multilingual natural language in 53 languages (15%) and source code in 43 programming languages (15%)"
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Nemotron-4 340B** is NVIDIA's family of three open-weight language models of June 2024, Nemotron-4-340B-Base, Nemotron-4-340B-Instruct and Nemotron-4-340B-Reward, each a decoder-only Transformer with causal attention masks. The base model has 96 blocks of width 18,432, grouped-query attention with 96 query heads and 8 key and value heads, squared ReLU activations in feed-forward blocks of width 73,728, rotary position embeddings, no bias terms, no dropout and untied input and output embeddings, a vocabulary of 256,000 tokens and a context of 4,096 tokens. It was pretrained on 9 trillion tokens, 8 trillion in the pretraining phase and 1 trillion in continued training, on a blend of 70% English text, 15% multilingual text in 53 natural languages and 15% source code in 43 programming languages. The instruct model is aligned by a two-stage supervised fine-tuning and then by preference fine-tuning with direct preference optimization and the report's reward-aware preference optimization, and the reward model replaces the final softmax with a linear head that predicts five attributes. Over 98% of the data used in the alignment is synthetically generated, and the report releases the synthetic data generation pipeline with the family.

```quote
Nemotron-4-340B-Base is similar in architecture to Nemotron-4-15B-Base (Parmar et al., 2024). It is a standard decoder-only Transformer architecture (Vaswani et al., 2017), with causal attention masks, uses Rotary Position Embeddings (RoPE) (Su et al., 2021), SentencePiece tokenizer (Kudo and Richardson, 2018), and squared ReLU activations in the MLP layers. It has no bias terms, has dropout rate of zero, and untied input-output embeddings. We also use grouped query attention (GQA) (Ainslie et al., 2023). The hyper-parameters for Nemotron-4-340B-Base are shown in Table 1. It has 9.4 billion embedding parameters and 331.6 billion non-embedding parameters.
```

## Remarks

- The architecture numbers are those of the configuration file of the released weights, at the `config` address, which agrees with Table 1 of the report on the depth, the width, the query heads, the key-value heads, the context length and the vocabulary, and it gives the feed-forward width of 73,728, which the report does not state. The report gives no head dimension; the configuration's width of 18,432 over 96 query heads gives 192, and the entry leaves it empty rather than state a number that no source gives.
- The report gives 9.4 billion embedding and 331.6 billion non-embedding parameters, which sum to 341.0 billion; the family's name rounds this to 340B. The input and output embeddings are untied, so the embedding count is the two embedding matrices of 256,000 by 18,432.
- The model has no mixture of experts: every layer has a dense feed-forward block of width 73,728, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. Every parameter acts on every token, and the entry leaves `active-parameters` empty rather than repeat the total.
- The configuration names the normalization `layernorm1p`, layer normalization whose gain is offset by one and which has no shift, and sets `transformer_block_type` to `pre_ln`, so the normalization stands before each sub-block. It also sets `normalize_attention_scores` and `apply_query_key_layer_scaling` to true; neither is the QK-norm of the `qk-norm` property, so that property is left empty.
- The configuration names the optimizer `distributed_fused_adam`, with betas 0.9 and 0.95, weight decay 0.1 and a learning rate of 1e-4, and the schedule `CosineAnnealing`, with 500 warmup steps, 50,000 constant steps and a minimum rate of 1e-7.
- The configuration gives a global batch size of 2308, but the report's Table 2 gives the largest batch as 2304 sequences and the entry uses that; 2304 sequences of 4,096 tokens are 9.44 million tokens.
- The precision is the released configuration's `precision: bf16`; the report mentions bfloat16 only as the H100's peak-throughput arithmetic (Section 2.3), not as the arithmetic of the training.
- The alignment also uses supervised fine-tuning and the report's reward-aware preference optimization, and the entry names only [[Direct preference optimization]] under `post-training` because the wiki has no entry for either.
- The report gives no release date; the entry takes June 2024 from the first version of the report, which announces the release.
