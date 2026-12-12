---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 236-billion-parameter mixture-of-experts code language model of June 2024, continued-pretrained from DeepSeek-V2 on 6 trillion further tokens and extended to a 128K context."
axis: architecture
source: "[[deepseek2024coder]]"
locator: "Abstract, Section 1, Section 2, Section 3.1, Section 3.2, Section 3.3, Section 3.4, Section 3.5"
built-from: "[[DeepSeek-V2]]"
# Release
developer: DeepSeek-AI
released: "2024-06"
open-weights: true
license: DeepSeek Model License
modalities: [text, code]
config: https://huggingface.co/deepseek-ai/DeepSeek-Coder-V2-Base/raw/main/config.json
# Size
parameters: 2.36e11
active-parameters: 2.1e10
layers: 60
width: 5120
ffn-width: 1536
head-dimension: 128
attention-heads: 128
key-value-heads:
vocabulary: 102400
context-length: 163840
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
layer-pattern: MLA in all 60 layers
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts: 160
active-experts: 6
shared-experts: 2
routing: "[[DeepSeekMoE]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.02e13
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size:
precision:
multi-token-prediction: false
data: 60% source code, 10% mathematics and 30% natural language, drawn from a code corpus of 1,170B tokens covering 338 programming languages, a mathematics corpus of 221B tokens and the DeepSeek-V2 natural-language corpus
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**DeepSeek-Coder-V2** is an open-weight mixture-of-experts code language model that DeepSeek-AI released in June 2024 in two sizes, a 16-billion-parameter model and the 236-billion-parameter model this entry describes, of which 21 billion parameters act on each token. It is [[DeepSeek-V2]] continued-pretrained on an additional 6 trillion tokens of a corpus that is 60% source code, 10% mathematics and 30% natural language, after the 4.2 trillion tokens that the DeepSeek-V2 checkpoint had already seen, so that it has been exposed to 10.2 trillion tokens in all; the code corpus covers 338 programming languages, up from 86 for DeepSeek-Coder, and the context is extended from 16K to 128K tokens with [[YaRN]]. Its 60 blocks of width 5120 keep the architecture of DeepSeek-V2: every block uses [[Multi-head latent attention]] with 128 heads of dimension 128, with a further 64 dimensions of each query and key carrying [[RoPE]], and every block but the first replaces the feed-forward network with a [[DeepSeekMoE]] layer of 2 shared experts and 160 routed experts of width 1536, of which 6 act on each token. It is trained with [[AdamW]] and a cosine decay of the learning rate after 2,000 warmup steps to a tenth of its initial value, and the chat model is aligned by supervised fine-tuning on 300 million tokens and reinforcement learning with [[Group relative policy optimization]].

```quote
We present DeepSeek-Coder-V2, an open-source Mixture-of-Experts (MoE) code language model that achieves performance comparable to GPT4-Turbo in code-specific tasks. Specifically, DeepSeek-Coder-V2 is further pre-trained from an intermediate checkpoint of DeepSeek-V2 with additional 6 trillion tokens. [...] Our architecture aligns with that of DeepSeekV2 (DeepSeek-AI, 2024). The hyperparameters settings, 16B and 236B, correspond to those used in DeepSeek-V2-Lite and DeepSeek-V2, respectively.
```

## Remarks

- The report states in Section 3.2 that the architecture follows DeepSeek-V2 and that the 236B hyperparameters are those of DeepSeek-V2, so the numbers are read from the configuration file of the released weights: 60 blocks, a hidden size of 5120, 128 attention heads, 160 routed and 2 shared experts of intermediate width 1536 with 6 routed experts active per token, and one dense feed-forward block before the mixture-of-experts blocks.
- The report gives 236B total and 21B active parameters (Table 2); the Hugging Face record of the released weights gives 235,741,434,880 parameters in BF16. This entry keeps the report's figures, as the wiki does for the other DeepSeek models.
- The head dimension is the configuration's `qk_nope_head_dim` of 128, the width of the non-rotary part of a query and a key, which is also the value dimension `v_head_dim`. The decoupled query and key that carry [[RoPE]] have a further `qk_rope_head_dim` of 64 dimensions, so a key is 192 wide in all. The entry leaves `key-value-heads` empty, as the entry of [[DeepSeek-V2-Lite]] does: the configuration sets `num_key_value_heads` to 128, but [[Multi-head latent attention]] recovers the keys and values of all heads from a latent vector of dimension 512 (`kv_lora_rank`) and caches that latent together with one decoupled key of dimension 64, rather than one key and value per head.
- The feed-forward width is the intermediate width of one routed expert, 1536 (`moe_intermediate_size`). The dense first block has an intermediate width of 12288 (`intermediate_size`), and the configuration's `first_k_dense_replace` is 1.
- The context length is the configuration's `max_position_embeddings` of 163840, the original 4096 positions scaled by the YaRN factor of 40. The report and the model card give a context of 128K tokens (Section 3.4), while the configuration's maximum position is 163840; the entry follows the configuration, which describes the released weights, and records the report's 128K here.
- The vocabulary is the configuration's 102400 tokens; the report says that the model uses the tokenizer of DeepSeek-V2, and the configuration's untied input and output embeddings follow from `tie_word_embeddings` being false.
- The report does not state the pretraining batch size or the training precision, so those properties are left empty; it says only that the batch size and the learning rates are adjusted according to the DeepSeek-V2 specifications (Section 3.3).
- The report says that training was unstable, with spikes in the gradient, and that the authors attributed this to "the exponential normalization technique" and reverted to "the conventional normalization method" (Section 3.2), without saying which layer the change concerns. The normalization layers of the released weights are [[RMSNorm]], which the configuration's `rms_norm_eps` field confirms; the placement of the normalization layers is not stated and is left empty.
- The 236B model is trained on next-token prediction alone, and the 16B model also with fill-in-the-middle at a rate of 0.5 (Section 3.1, Table 2), so `multi-token-prediction` is false for this entry.
- The post-training of the chat model is supervised fine-tuning on a 300M-token instruction set followed by reinforcement learning with [[Group relative policy optimization]] and a reward model trained on compiler feedback for code (Section 3.5). The entry has no entry of the catalogue for supervised fine-tuning to name.
- `built-from` names [[DeepSeek-V2]], the model whose intermediate checkpoint this one continues from; the report does not call DeepSeek-Coder-V2 a variant of it.
