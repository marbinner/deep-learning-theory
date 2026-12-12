---
type: definition
kind: object
family: trained-model
summary: "Microsoft's open-weight 3.8-billion-parameter dense decoder-only language model of April 2024, trained on 3.3 trillion tokens and post-trained with supervised fine-tuning and direct preference optimization."
axis: architecture
source: "[[abdin2024phi]]"
locator: "Abstract; Sections 2 and 4; the configuration and modelling file of the released weights; the model card (`microsoft2024phi3mini`)"
# Release
developer: Microsoft
released: "2024-04"
open-weights: yes
license: MIT
modalities: text
config: https://huggingface.co/microsoft/Phi-3-mini-4k-instruct/raw/main/config.json
# Size
parameters: 3.8e9
active-parameters:
layers: 32
width: 3072
ffn-width: 8192
head-dimension: 96
attention-heads: 32
key-value-heads: 32
vocabulary: 32064
context-length: 4096
tied-embeddings: no
# Attention
token-mixer: ["[[Multi-head attention]]", "[[Sliding-window attention]]"]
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
training-tokens: 3.3e12
optimizer:
schedule:
batch-size:
precision: bf16
multi-token-prediction:
data: "Heavily filtered publicly available web data selected for its educational level, and synthetic LLM-generated data, in two pretraining phases: phase 1 mostly web sources for general knowledge and language understanding, and phase 2 more heavily filtered web data with synthetic data for logical reasoning and niche skills (Section 2)."
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Phi-3-mini** is Microsoft's open-weight 3.8-billion-parameter dense decoder-only language model of April 2024, a [[Transformers|transformer]] with 32 blocks of width 3072 that the report describes as built on a block structure similar to Llama-2, with Llama-2's tokenizer and its vocabulary of 32,064 tokens. Each block has 32 attention heads of dimension 96, with 32 key and value heads, and a gated feed-forward block of intermediate width 8192 whose gate is the [[SiLU]] activation, that is, a [[SwiGLU]]; [[RoPE]] encodes the positions, [[RMSNorm]] stands before the attention and the feed-forward sub-layers, and [[Residual connection|residual connections]] join them. The 4K-context configuration of the released weights sets a sliding window of 2047 tokens, and the report introduces a 128K-context variant, phi-3-mini-128K, that reaches 128K by [[LongRoPE]]. The model was pretrained in bfloat16 on 3.3 trillion tokens of heavily filtered public web data and synthetic data in two phases, and post-trained with supervised fine-tuning and [[Direct preference optimization|direct preference optimization]].

```quote
The phi-3-mini model is a transformer decoder architecture [VSP+17], with default context length $4K$. We also introduce a long context version via LongRope [DZZ+24a] that extends the context length to $128K$, called phi-3-mini-128K. [...] The model uses $3072$ hidden dimension, $32$ heads and $32$ layers. We trained using bfloat16 for a total of 3.3T tokens.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released 4K weights, at the address in `config`: 32 layers, a hidden size of 3072, an intermediate size of 8192, 32 attention heads, 32 key and value heads, a vocabulary of 32,064 tokens, a maximum of 4096 positions, untied input and output embeddings, a rotary base of 10,000, a sliding window of 2047 and a storage type of bfloat16. The report gives the 3072 hidden dimension, the 32 heads, the 32 layers, the 4K default context, the vocabulary of 32,064 and the bfloat16 training, but not the feed-forward width, the key and value heads, the sliding window or the tied embeddings; the configuration describes the released weights. The head dimension of 96 is the configuration's hidden size divided by its number of attention heads, and the report gives no head dimension.
- The configuration's `hidden_act` is `silu`, and the modelling file of the released weights computes the feed-forward block as a gated product, taking one projection through the SiLU and multiplying it entry by entry by a second projection before the output projection; the entry links [[SwiGLU]], the gated linear unit with the SiLU gate, and [[SiLU]]. The report does not name the activation.
- The modelling file instantiates `Phi3RMSNorm` before the attention and before the feed-forward block of every layer and adds the residual connection after each; the report and the configuration do not state the normalization or where it stands, so `normalization`, `norm-placement` and `connection` are read from the modelling file.
- The configuration's `sliding_window` is 2047, and the modelling file applies the window when the sequence is longer than it; the report does not mention a sliding window, so `token-mixer` names both [[Multi-head attention]] and [[Sliding-window attention]] from the configuration and the modelling file. The 128K variant's configuration sets `sliding_window` to 262144, larger than its 131072-token context, and `rope_scaling` of type `longrope` with `max_position_embeddings` 131072 and `original_max_position_embeddings` 4096, so that variant uses full attention and [[LongRoPE]]; the entry's `config`, `context-length` and `positional-encoding` are those of the 4K variant, which is the model of April 2024, and the body names the 128K variant.
- The modelling file applies no normalization to the queries or keys before their product, but neither the report nor the configuration states this, so `qk-norm` is left empty.
- The model is dense: the report and the configuration name no expert, no router and no dense-layer pattern, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is left empty because no source gives a separate active count.
- The parameter count of 3.8 billion and the 3.3 trillion training tokens are the report's; the report gives both in the abstract and Section 2. The model card of the released 4K weights (`microsoft2024phi3mini`, https://huggingface.co/microsoft/Phi-3-mini-4k-instruct) also gives 3.8 billion parameters, and its training section describes the June 2024 update of the repository, trained between May and June 2024 on 4.9 trillion tokens and released in June 2024, rather than the April model; the entry keeps the April model's 3.3 trillion tokens and release, and the report's first version is dated 2024-04-22. The card gives the MIT licence, which no other source states.
- The pretraining data is the report's: heavily filtered public web data and synthetic LLM-generated data in two sequential phases, the first mostly web sources and the second more heavily filtered web data with synthetic data. The model card's description of the data of the June 2024 update adds selected high-quality educational data and code and high-quality chat-format supervised data; the `data` property keeps the report's description of the April model.
- Post-training went through supervised fine-tuning and [[Direct preference optimization]], as the report states for phi-3 and the model card states for the released weights. The wiki has no entry of the family `rl-algorithm` or `loss` for supervised fine-tuning, so `post-training` names only direct preference optimization, and the body names the supervised fine-tuning stage.
- The report and the model card state no optimizer, learning-rate schedule, batch size, number of tokens predicted at each position, reasoning mode or teacher model, so `optimizer`, `schedule`, `batch-size`, `multi-token-prediction`, `reasoning-mode` and `distilled-from` are left empty.
