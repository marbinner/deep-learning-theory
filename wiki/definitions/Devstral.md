---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's and All Hands AI's open-weight 24-billion-parameter dense code-agent model of May 2025, trained to solve real GitHub issues over code agent scaffolds, with a 128k-token context."
aliases: ["Devstral Small", "Devstral Small 1.0", "Devstral-Small-2505"]
axis: architecture
source: "[[mistral2025devstral]]"
locator: "Sections 2.1-2.3"
# Release
developer: Mistral AI and All Hands AI
released: "2025-05-21"
open-weights: true
license: Apache 2.0
modalities: [text]
config: https://huggingface.co/mistralai/Devstral-Small-2505/raw/main/config.json
# Size
parameters: 2.4e10
layers: 40
width: 5120
ffn-width: 32768
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 131072
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SiLU]]"
# Residual stream
normalization: "[[RMSNorm]]"
# Post-training
post-training:
review: draft
---

**Devstral** is an open-weight language model of May 2025 that Mistral AI built with All Hands AI as an agentic model for software engineering tasks: it is trained to solve real GitHub issues and to run over code agent scaffolds such as OpenHands or SWE-Agent. The technical report describes it as a dense Transformer of 24 billion parameters based on Mistral Small 3, with 40 layers and [[Grouped-query attention]], pre-trained on diverse sources of text including natural language and code, and extended to a context of 128k tokens; its post-training is two stages of fine-tuning on filtered agent rollouts, followed by policy optimization on further rollouts. The [[Devstral Small model card|model card]] of the released weights says the model is finetuned from Mistral-Small-3.1 and is text-only, its vision encoder having been removed before fine-tuning. The configuration of the released weights gives the architecture: 32 query heads and 8 key and value heads of dimension 128, a feed-forward width of 32768 with the [[SiLU]] activation, [[RoPE]] for positions and [[RMSNorm]] for the residual stream, a vocabulary of 131,072 tokens and untied input and output embeddings.

```quote
Devstral-Small is a dense Transformer consisting of a total of 24 billion parameters. It is based on Mistral Small 3, has 40 layers and uses grouped query attention. The model is pre-trained on diverse sources of text including both natural language and code. A long context extension phase boosts the model context size to 128k tokens suitable for code agent and other long context tasks.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`: 40 layers, a hidden size of 5120, an intermediate size of 32768, 32 attention heads and 8 key-value heads of head dimension 128, a longest position of 131,072 tokens, `tie_word_embeddings` false and `hidden_act` `silu`. The configuration names the positional encoding by its `rope_theta` of 1,000,000,000 and the normalization by `rms_norm_eps`. The technical report agrees on the 24 billion parameters, the 40 layers, the grouped query attention and the 128k context.
- The 32 query heads and 8 key and value heads of dimension 128 make the attention [[Grouped-query attention]], in which four query heads share each key and value head.
- The technical report says the model is based on Mistral Small 3; the [[Devstral Small model card|model card]] says it is finetuned from Mistral-Small-3.1 and that its vision encoder was removed before fine-tuning, so `modalities` is text only. `distilled-from` is left empty: the card names the checkpoint the model is finetuned from, not a model whose outputs it was trained on. The two names differ: the report's "Mistral Small 3" and the card's "Mistral-Small-3.1" are the family the model comes from, and the card's repository is the released checkpoint of the family's instruction-tuned model.
- The report gives no number of training tokens, no optimizer, learning-rate schedule, batch size or training precision, no description of the pretraining data beyond diverse text sources, and no recipe for the policy-optimization stage, so `training-tokens`, `optimizer`, `schedule`, `batch-size`, `precision`, `multi-token-prediction`, `data` and `post-training` are left empty. The card gives no number of parameters that act on one token and the configuration has no mixture-of-experts fields, so `active-parameters`, `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. The card and the report do not state where the normalization stands relative to each block, how the blocks are connected, or whether queries and keys are normalized before their product, so `norm-placement`, `connection` and `qk-norm` are left empty. Neither source states whether the model has a reasoning mode of its own, so `reasoning-mode` is left empty.
- The [[Devstral announcement|announcement]] and the [[Devstral Small model card|model card]] give the release date and the Apache 2.0 licence.
