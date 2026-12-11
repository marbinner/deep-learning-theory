---
type: definition
kind: object
family: trained-model
summary: "EleutherAI's suite of 16 decoder-only language models from 70M to 12B parameters: two suites, one trained on the Pile and one on a deduplicated copy, each in a fixed data order, with 154 checkpoints each."
axis: architecture
source: "[[biderman2023pythia]]"
locator: "Abstract; Sections 2.2-2.4 and Appendix E"
# Release
developer: "EleutherAI"
released: "2023-03-31"
open-weights: yes
license: "Apache 2.0"
modalities: text
config: https://huggingface.co/EleutherAI/pythia-12b/raw/main/config.json
# Size
parameters: 11846072320
active-parameters:
layers: 36
width: 5120
ffn-width: 20480
head-dimension:
attention-heads: 40
key-value-heads:
vocabulary: 50688
context-length: 2048
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[GELU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 299892736000
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "2,097,152 tokens (1,024 sequences of 2,048 tokens)"
precision: fp16
multi-token-prediction:
data: "The Pile, a curated collection of English language datasets (the model card gives 825 GiB from 22 sources); the Pythia-12B weights belong to the suite trained on the Pile as it is, and the deduplicated suite of the same size is trained on a copy near-deduplicated with MinHashLSH, about 207B tokens."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Pythia** is EleutherAI's suite of 16 decoder-only autoregressive language models, in eight sizes from 70M to 12B parameters, each size trained twice, once on the Pile and once on a near-deduplicated copy of it, so that every model of a suite sees the same data in the same order, and 154 checkpoints of every model are released. What is particular to it is this controlled setup rather than a new architecture: the blocks largely follow GPT-3, with the deviations the report lists, and the models are trained with the GPT-NeoX library; they use [[Multi-head attention]] over [[RoPE|rotary position embeddings]] applied to a quarter of the dimensions of each head, [[GELU]] feed-forward blocks and [[Layer normalization (definition)|layer normalization]], untied input and output embeddings, and attention and feed-forward computed in parallel. The numbers here are those of the largest model, Pythia-12B, read from its published configuration file and model card: 11,846,072,320 parameters in all, 36 layers of width 5,120, a feed-forward width of 20,480, 40 attention heads, a vocabulary of 50,688 tokens and a context of 2,048 tokens. Every model was trained for 299,892,736,000 tokens with [[Adam]], a batch of 2,097,152 tokens, a [[Cosine decay|cosine decay]] of the learning rate to a tenth of its maximum after a warmup of the first 1% of the steps, in fp16, and the suite is released under the Apache 2.0 licence.

```quote
How do large language models (LLMs) develop and evolve over the course of training? How do these patterns change as models scale? To answer these questions, we introduce Pythia, a suite of 16 LLMs all trained on public data seen in the exact same order and ranging in size from 70M to 12B parameters. We provide public access to 154 checkpoints for each one of the 16 models, alongside tools to download and reconstruct their exact training dataloaders for further study. We intend Pythia to facilitate research in many areas, and we present several case studies including novel results in memorization, term frequency effects on few-shot performance, and reducing gender bias.
```

## Remarks

- The suite has eight sizes, and the size properties here are those of the largest, Pythia-12B, read from its published configuration file and model card; the paragraph says so. The other seven sizes have their own configurations, with fewer layers, a smaller width and fewer heads.
- The report's Table 1 gives non-embedding parameter counts, and the model card gives the total parameter count, 11,846,072,320 for Pythia-12B; the entry uses the total, as the model's name does.
- Neither the report nor the configuration states the width of one attention head, the number of key and value heads, whether queries and keys are normalized before their product, or where the normalization stands relative to each block, so `head-dimension`, `key-value-heads`, `qk-norm` and `norm-placement` are left empty. The configuration's `use_parallel_residual` is true, which is the parallel attention and feed-forward block that the report describes.
- The configuration gives `vocab_size` 50,688 and `max_position_embeddings` 2,048, and the report's Table 6 gives the same sequence length. The vocabulary is that of the GPT-NeoX tokenizer.
- The report says that the current version of the suite, v1, replaced the preliminary v0 on 31 March 2023 (Appendix B); the Hugging Face repository was created on 28 February 2023 for v0, so `released` is the day of the v1 release.
- The configuration's `torch_dtype` is float16 and the report's Table 6 enables fp16 training; the entry records the training precision.
