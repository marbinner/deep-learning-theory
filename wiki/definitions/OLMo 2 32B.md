---
type: definition
kind: object
family: trained-model
summary: "The Allen Institute for AI's 32-billion-parameter dense decoder-only language model of March 2025: 64 layers of grouped-query attention, pretrained on 6.6 trillion tokens and post-trained with the Tülu 3 recipe."
axis: architecture
source: "[[olmo2024twoolmo2furious]]"
locator: "Table 3; Sections 2.1, 2.3, 2.4 and 5"
# Release
developer: "Allen Institute for AI"
released: "2025-03"
open-weights: yes
license: "Apache 2.0"
modalities: text
config: https://huggingface.co/allenai/OLMo-2-0325-32B/raw/main/config.json
# Size
parameters: 32234279936
active-parameters:
layers: 64
width: 5120
ffn-width: 27648
head-dimension: 128
attention-heads: 40
key-value-heads: 8
vocabulary: 100352
context-length: 4096
tied-embeddings: no
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: yes
# Feed-forward
activation: "[[SwiGLU]]"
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
training-tokens: 6.6e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "2048 sequences"
precision:
multi-token-prediction:
data: "Pretraining: OLMo 2 Mix 1124, about 3.9 trillion tokens of which over 95% from the web (DCLM baseline, StarCoder, peS2o, arXiv, OpenWebMath, Algebraic Stack, Wikipedia and Wikibooks), then mid-training on Dolmino Mix 1124, which up-samples high-quality web documents, curated sources and synthetic mathematics data."
# Post-training
post-training: ["[[Direct preference optimization]]", "[[Group relative policy optimization]]", "[[Reinforcement learning with verifiable rewards]]"]
reasoning-mode: none
distilled-from:
review: draft
---

**OLMo 2 32B** is the largest dense decoder-only transformer of the OLMo 2 family of the Allen Institute for AI, released with open weights on Hugging Face as `allenai/OLMo-2-0325-32B`, with 64 layers of width 5120, [[Grouped-query attention]] with 40 query heads of dimension 128 and 8 key-value heads, a [[SwiGLU]] feed-forward block of width 27648, [[RMSNorm]] on the outputs of each sub-block before its residual addition ([[Residual connection]]), QK-norm, [[RoPE]] with a rotary base of 500,000, untied embeddings and a vocabulary of 100,352 tokens over a context of 4096 tokens. What is particular about it among the family is its attention: the 32B model switches from the multi-head attention of the 7B and 13B models to grouped-query attention to scale it, as the report says, inspired by its use in the concurrent Qwen 3 model ([[olmo2024twoolmo2furious]], Section 2.3). It was pretrained in two stages on 6.6 trillion tokens in all — OLMo 2 Mix 1124, about 3.9 trillion tokens over 95% of it web data, then Dolmino Mix 1124 — with [[AdamW]] under a cosine schedule over a batch of 2048 sequences, and its final checkpoint averages three mid-training runs of 100 billion tokens and one of 300 billion tokens; the instruction variant was then post-trained with the Tülu 3 recipe — supervised finetuning, [[Direct preference optimization]] on on-policy data, and [[Reinforcement learning with verifiable rewards]] with [[Group relative policy optimization]], which needs no reward model.

```quote
Key details include our switch from multi-head attention (MHA) to grouped query attention (GQA) (Ainslie et al., 2023) to scale the 32B model, inspired by its use in concurrent work Qwen 3 (Yang et al., 2025).
```

## Remarks

- The parameter count is the exact total of the released safetensors files, read from the Hugging Face API for `allenai/OLMo-2-0325-32B` (32,234,279,936, float32); the report labels the model only as a 32B parameter variant. The report's own rule for the feed-forward width — approximately $\frac{8}{3}d$, rounded to the closest multiple of 128 (Section 2.1) — would give 13,696 for $d = 5120$, not the released width, and the report never states the released width: `ffn-width` follows the `config.json`, which gives 27,648 for `intermediate_size`; the report does state the head counts (40/8, Table 3) and the sequence length (4096, Table 3), and the vocabulary, the head dimension and the untied embeddings come from the `config.json`, which the report does not state.
- `precision` is left empty: the report never states the number formats of training, and the `float32` of the `config.json` is the dtype in which the released weights are stored, not a disclosed training precision.
- `norm-placement` is left empty: the report's "reordered norm" normalizes the outputs of the attention and MLP sub-blocks before the residual addition — $h := x + \text{RMSNorm}(\text{Attention}(x))$ — which is none of the pre, post or sandwich placements the property allows.
- The report is internally inconsistent in two places this entry notes but does not resolve: the z-loss weight is $10^{-5}$ in Table 1 but $10^{-4}$ times the square of the log of the softmax denominator in Section 3.3.3, and the caption of Table 9 says the 32B pretraining checkpoints were trained on 7 trillion tokens while Section 2.3 says 6.06 trillion; `training-tokens` follows Section 2.3's total of 6.6 trillion. The report also raises the rotary base from 10,000 to 500,000, matching Llama 3 ([[olmo2024twoolmo2furious]], Section 2.1).
- `released` is "2025-03" at month granularity: the report does not date the model, and the Hugging Face repository was created on 2025-02-23, its weights were uploaded on 2025-03-10 and the checkpoint folder finalized on 2025-03-13; the model card's own name for the repository is OLMo-2-0325-32B.
- The post-training property lists only the methods that have an entry of the catalogue: the report's Tülu 3 recipe is supervised finetuning, then on-policy [[Direct preference optimization]], then RLVR with [[Group relative policy optimization]] for the 1B and 32B models; supervised finetuning has no entry in the `rl-algorithm` or `loss` families, so it is described here and not linked. The instruction-tuned checkpoints (`allenai/OLMo-2-0325-32B-Instruct`) follow the same recipe with a 32B SFT mix of 866,138 prompts and post-training learning rates of $4\times 10^{-6}$ (SFT), $2\times 10^{-6}$ (DPO) and $5\times 10^{-7}$ (RLVR).
- The model card has changed on points this entry follows the report on. The card's 32B row now says "SFT + DPO + GRPO" (changed 2025-04-29), matching the report; until then it said "SFT + DPO + PPO", though the report states RLVR is done with GRPO for the 1B and 32B models, with no reward model. The card's first 32B row (2025-03-06) gave 40 layers and two 100B-token mid-training runs; the layer count was corrected to 64 on 2025-03-13, and the two-runs cell stood until 2025-03-26, when it became three runs, as the report says (three 100B-token runs and one 300B-token run).