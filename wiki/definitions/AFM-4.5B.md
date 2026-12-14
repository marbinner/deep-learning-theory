---
type: definition
kind: object
family: trained-model
summary: "Arcee AI's 4.5-billion-parameter instruction-tuned language model, released under Apache 2.0 as arcee-ai/AFM-4.5B on Hugging Face, pretrained on 8T tokens with grouped-query attention and a squared-ReLU feed-forward block."
axis: architecture
source: "[[AFM-4.5B model card]]"
locator: "Section 1; the model card and the configuration file of arcee-ai/AFM-4.5B on Hugging Face"
# Release
developer: "Arcee AI"
released: "2025-07-29"
open-weights: yes
license: "Apache 2.0"
modalities: [text]
config: https://huggingface.co/arcee-ai/AFM-4.5B/raw/main/config.json
# Size
parameters: 4619189760
active-parameters:
layers: 36
width: 2560
ffn-width: 18432
head-dimension: 128
attention-heads: 20
key-value-heads: 4
vocabulary: 128005
context-length: 65536
tied-embeddings: no
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[YaRN]]"
qk-norm:
# Feed-forward
activation: "[[Squared ReLU]]"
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
training-tokens: 8e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "8 trillion tokens curated with DatologyAI: 6.5 trillion of general pretraining data, then 1.5 trillion of midtraining data with a focus on mathematical reasoning and code generation; the BeyondWeb paper reports that its curation platform curated a 7T-token pretraining dataset for this model"
# Post-training
post-training: "[[Reinforcement learning with verifiable rewards]]"
reasoning-mode: none
distilled-from:
review: draft
---

**AFM-4.5B** is the first model of the Arcee Foundation Model family of Arcee AI: a 4.5-billion-parameter decoder-only transformer, on Hugging Face as `arcee-ai/AFM-4.5B`, instruction-tuned from its own base model `arcee-ai/AFM-4.5B-Base` and released with it under the Apache 2.0 licence on 29 July 2025. Its base model was pretrained from scratch on 8 trillion tokens — 6.5 trillion of general pretraining data, then 1.5 trillion of midtraining data with a focus on mathematical reasoning and code generation — with the data curated by DatologyAI, whose BeyondWeb paper reports that its curation platform curated a 7T-token pretraining dataset for this model. Its feed-forward block uses the squared ReLU activation in place of the gated linear unit, which Arcee says enables sparsification while maintaining or exceeding performance benchmarks; its attention is grouped-query attention, its positions are encoded by rotary embeddings extended to a context of 65,536 tokens by YaRN, its normalization is RMSNorm before each sublayer with residual connections around both, and its input and output embeddings are untied. The published configuration gives 36 layers of width 2560, a feed-forward width of 18432, 20 query heads of dimension 128 sharing 4 key and value heads and a vocabulary of 128,005 tokens, and the safetensors index of the released weights, `https://huggingface.co/arcee-ai/AFM-4.5B/raw/main/model.safetensors.index.json`, counts 4,619,189,760 parameters. After pretraining the model went through supervised fine-tuning on instruction data and then reinforcement learning on verifiable rewards and for human preference, and it has no dedicated reasoning or thinking mode.

```quote
AFM-4.5B is a 4.5 billion parameter instruction-tuned model developed by Arcee.ai, designed for enterprise-grade performance across diverse deployment environments from cloud to edge. The base model was trained on a dataset of 8 trillion tokens, comprising 6.5 trillion tokens of general pretraining data followed by 1.5 trillion tokens of midtraining data with enhanced focus on mathematical reasoning and code generation. [...] The instruction-tuned model was further refined through reinforcement learning on verifiable rewards as well as for human preference. [...] The model architecture follows a standard transformer decoder-only design based on Vaswani et al., incorporating several key modifications for enhanced performance and efficiency. Notable architectural features include grouped query attention for improved inference efficiency and ReLU^2 activation functions instead of SwiGLU to enable sparsification while maintaining or exceeding performance benchmarks.
```

## Remarks

- The paper note `maini2025beyondweb` is the only paper source this entry names; the passage quoted above is from the model card of `arcee-ai/AFM-4.5B` on Hugging Face, the page that introduces the model, which is not on arXiv and so has no paper note: its opening paragraph and, with `[...]` between them, the card's architecture paragraph. The BeyondWeb paper, arXiv:2508.10975, states in Section 1 that its curation platform curated the 7T-token pretraining dataset for the model, citing Arcee's launch post; it reports no number about AFM-4.5B itself.
- The architectural numbers are read from the configuration file of the released weights, `https://huggingface.co/arcee-ai/AFM-4.5B/raw/main/config.json`: `num_hidden_layers` 36, `hidden_size` 2560, `intermediate_size` 18432, `num_attention_heads` 20, `num_key_value_heads` 4, `head_dim` 128, `vocab_size` 128005, `max_position_embeddings` 65536 and `tie_word_embeddings` false. The model card rounds the size to 4.5 billion and states no architecture numbers of its own; the safetensors index of the released weights, `https://huggingface.co/arcee-ai/AFM-4.5B/raw/main/model.safetensors.index.json`, counts 4,619,189,760 parameters, which is the exact count the entry takes. The card and the configuration agree on every number the card states.
- The token mixer, the positional encoding, the activation, the normalization, its placement and the residual connections follow from the model card and the published configuration: the card names grouped query attention and ReLU² in place of SwiGLU; the configuration's `hidden_act` is `relu2`, which is the squared ReLU, and its `rope_scaling` names the YaRN method with `original_max_position_embeddings` 4096 and `factor` 20. The reference implementation of `ArceeForCausalLM` in the `transformers` library applies RMSNorm before the attention and before the feed-forward block of every layer, adds a residual connection around both, applies rotary embeddings to the queries and the keys, and has no normalization of the queries or the keys, so `qk-norm` is left empty. Every layer has the same token mixer, so `layer-pattern` is empty.
- `training-tokens: 8e12` is what the model card states for the base model: 6.5 trillion pretraining tokens plus 1.5 trillion midtraining tokens. The launch post of 29 July 2025 and the model card agree on this figure; the preview post of 18 June 2025 gave 6.58 trillion curated tokens for the general stage, which the card rounds to 6.5 trillion, and the BeyondWeb paper reports 7 trillion tokens for the curated dataset its platform produced. The entry takes the card's 8 trillion.
- `released` is 29 July 2025, the date the launch post of Arcee AI announces the weights of both `arcee-ai/AFM-4.5B` and `arcee-ai/AFM-4.5B-Base` on Hugging Face; the repository record of `arcee-ai/AFM-4.5B` gives the same date for its first commit. The licence is the Apache 2.0 that the launch post, the model card and the repository metadata state.
- `post-training` names reinforcement learning with verifiable rewards, which the model card and the launch post state for the released model ("reinforcement learning on verifiable rewards as well as for human preference"); the wiki has no entry for the human-preference part of that post-training that the property takes as an entry of the families `rl-algorithm` or `loss` that the property admits, and the supervised fine-tuning that precedes it is not an entry of either family, as the BitNet b1.58 2B4T and Alpaca 7B entries record for the same reason. The preview post of 18 June 2025 describes the post-training of the preview checkpoint as checkpoint merging, supervised fine-tuning, reinforcement learning with verifiable rewards, KTO and further merging; the entry names the methods of the released model, not those of the preview.
- `reasoning-mode: none`: the launch post states that the released model "does not have a dedicated 'reasoning' or 'thinking' mode at this time".
- `precision` is left empty: no source states the training precision. The configuration's `torch_dtype` of bfloat16 is the storage format of the released weights and not a statement about training.
- The optimizer, the learning-rate schedule, the batch size and whether more than the next token is predicted are left empty: no source states them. `multi-token-prediction` is left empty: no source says the model was trained to predict more than the next token.
- The model is dense: it has no mixture-of-experts layer, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty. `distilled-from` is left empty: the model was fine-tuned from its own base model, which has no entry of the catalogue, and no source says it was trained on the outputs of another model.
- The page has no picture: no figure of `dlt figures` plots this page's subject, and the entry draws no diagram of its own.