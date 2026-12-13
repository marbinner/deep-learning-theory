---
type: definition
kind: object
family: trained-model
summary: "Microsoft's open-weight 14-billion-parameter dense decoder-only language model of May 2024, trained on 4.8 trillion tokens and post-trained with supervised fine-tuning and direct preference optimization."
axis: architecture
source: "[[abdin2024phi]]"
locator: "Abstract; Sections 2, 4 and 5; the configuration and modelling file of the released weights; the model card (`microsoft2024phi3medium`)"
# Release
developer: Microsoft
released: "2024-05-21"
open-weights: yes
license: MIT
modalities: text
config: https://huggingface.co/microsoft/Phi-3-medium-4k-instruct/raw/main/config.json
# Size
parameters: 1.4e10
active-parameters:
layers: 40
width: 5120
ffn-width: 17920
head-dimension: 128
attention-heads: 40
key-value-heads: 10
vocabulary: 32064
context-length: 4096
tied-embeddings: no
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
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
training-tokens: 4.8e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The same data as for phi-3-mini, trained for slightly more epochs: heavily filtered publicly available web data and synthetic LLM-generated data, in the report's two pretraining phases of general knowledge and language understanding, then logical reasoning and niche skills (Section 2)."
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Phi-3-medium** is Microsoft's open-weight 14-billion-parameter dense decoder-only language model of May 2024, which the Phi-3 technical report trained with the same tokenizer and architecture as phi-3-mini and on the same data for slightly more epochs, 4.8 trillion tokens in all. The report says phi-3-mini is built on a block structure similar to Llama-2 with Llama-2's tokenizer and its vocabulary of 32,064 tokens, and that phi-3-medium uses the same tokenizer and architecture as phi-3-mini; the released 4K weights have 40 blocks of width 5120, each with 40 query heads of dimension 128 sharing 10 key and value heads, in [[Grouped-query attention]], and a gated feed-forward block of intermediate width 17920 whose gate is the [[SiLU]] activation, that is, a [[SwiGLU]]. [[RoPE]] encodes the positions, [[RMSNorm]] stands before the attention and the feed-forward sub-layers, and [[Residual connection|residual connections]] join them. The Phi-3 report gives no sliding window and no key-value sharing for phi-3-medium; the Phi-4 report says phi-3-medium used a 2K sliding window, and the 4K configuration of the released weights sets `sliding_window` to 2047, so `token-mixer` reads both [[Grouped-query attention]] and [[Sliding-window attention]] from the configuration and the modelling file of the released weights. The model card announces the 128K variant Phi-3-medium-128k-instruct. The model was post-trained with supervised fine-tuning and [[Direct preference optimization|direct preference optimization]], and its safety alignment went through the same red-teaming process as phi-3-small's and phi-3.5-MoE's, with identical datasets and slightly more samples.

```quote
We also provide parameter-scaling results with a 7B, 14B models trained for 4.8T tokens, called phi-3-small, phi-3-medium, both significantly more capable than phi-3-mini (e.g., respectively 75%, 78% on MMLU, and 8.7, 8.9 on MT-bench). [...] For comparison with other Phi series models, phi-3.5-MoE uses the same tokenizer as phi-3-medium and phi-3-mini with vocabulary size of 32064.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released 4K weights, at the address in `config`: 40 layers, a hidden size of 5120, an intermediate size of 17920, 40 attention heads, 10 key and value heads, a vocabulary of 32,064 tokens, a maximum of 4096 positions, untied input and output embeddings, a rotary base of 10,000, a sliding window of 2047 and a storage type of bfloat16. The report gives the 14 billion parameters, the 40 heads, the 40 layers, the embedding dimension of 5120, the vocabulary of 32,064 (which it states for phi-3.5-MoE's tokenizer, the same as phi-3-medium's) and the 4.8 trillion training tokens, but not the feed-forward width, the key and value heads, the sliding window or the tied embeddings; the configuration describes the released weights. The head dimension of 128 is the configuration's hidden size divided by its number of attention heads, and the report gives no head dimension.
- The report says phi-3-medium uses the same tokenizer and architecture as phi-3-mini, and the Phi-4 report says its architecture closely follows phi-3-medium's, except that it uses the tiktoken tokenizer with a padded vocabulary size of 100,352 and full attention over the 4K context, rather than the 2K sliding window used in phi-3-medium. The modelling file of the released weights computes the feed-forward block as a gated product, taking one projection through the SiLU and multiplying it entry by entry by a second projection before the output projection, with `hidden_act: silu`; the entry links [[SwiGLU]], the gated linear unit with the SiLU gate, and [[SiLU]]. The report does not name the activation.
- The modelling file instantiates `Phi3RMSNorm` before the attention and before the feed-forward block of every layer and adds the residual connection after each; the report and the configuration do not state the normalization or where it stands, so `normalization`, `norm-placement` and `connection` are read from the modelling file.
- The configuration gives 40 query heads and 10 key and value heads, four query heads per key and value head, which is [[Grouped-query attention]]; its `sliding_window` is 2047, and the modelling file applies the window when the sequence is longer than it. The report does not mention either for phi-3-medium, so `token-mixer` names both [[Grouped-query attention]] and [[Sliding-window attention]] from the configuration and the modelling file; the Phi-4 report states that phi-3-medium used a 2K sliding window and full attention over the 4K context.
- The 128K variant's configuration sets `sliding_window` to 131072, equal to its 131072-token context, and `rope_scaling` of type `su` with the short and long factors the configuration lists and `original_max_position_embeddings` 4096, so that variant rescales the rotary frequencies beyond 4096 positions; the entry's `config`, `context-length` and `positional-encoding` are those of the 4K variant, which is the model of May 2024, and the body names the 128K variant.
- The modelling file applies no normalization to the queries or keys before their product, but neither the report nor the configuration states this, so `qk-norm` is left empty.
- The model is dense: the report and the configuration name no expert, no router and no dense-layer pattern, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is left empty because no source gives a separate active count.
- The 4.8 trillion training tokens are the report's ("4.8T tokens total as for phi-3-small", the abstract giving "trained for 4.8T tokens"); the model card of the released weights (`microsoft2024phi3medium`, https://huggingface.co/microsoft/Phi-3-medium-4k-instruct) also gives 4.8T training tokens, 512 H100-80G GPUs, 42 days of training, training between February and April 2024 and the release date of May 21, 2024. The card gives the MIT licence, which no other source states.
- The pretraining data is the report's: the same data as phi-3-mini's, which Section 2 describes as heavily filtered publicly available web data according to the "educational level" and synthetic LLM-generated data, pre-trained in two sequential phases, the first mostly web sources and the second more heavily filtered web data with synthetic data. The model card's description of the released weights adds selected high-quality educational data, code and high-quality chat-format supervised data, and the card says the 4.8 trillion tokens include 10% multilingual.
- Post-training went through supervised fine-tuning and [[Direct preference optimization]], as the report states for phi-3 and the model card states for the released weights. The wiki has no entry of the family `rl-algorithm` or `loss` for supervised fine-tuning, so `post-training` names only direct preference optimization, and the body names the supervised fine-tuning stage.
- The report and the model card state no optimizer, learning-rate schedule, batch size, training precision, number of tokens predicted at each position, reasoning mode or teacher model, so `optimizer`, `schedule`, `batch-size`, `precision`, `multi-token-prediction`, `reasoning-mode` and `distilled-from` are left empty.
