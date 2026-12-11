---
type: definition
kind: object
family: trained-model
summary: "Xiaomi's open-weight dense decoder-only language model of April 2025, trained from scratch for reasoning on 25 trillion tokens and post-trained by supervised fine-tuning and reinforcement learning."
axis: architecture
source: "[[xiaomi2025mimo]]"
locator: "Section 2.2; Section 2.3"
# Release
developer: Xiaomi
released: "2025-04"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/XiaomiMiMo/MiMo-7B-RL/raw/main/config.json
# Size
parameters: 7833409536
active-parameters:
layers: 36
width: 4096
ffn-width: 11008
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 151680
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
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
training-tokens: 2.5e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size:
precision:
multi-token-prediction: true
data: "Web pages, academic papers, books, programming code and synthetic reasoning data, mixed in three stages; mathematics and code are raised to about 70% of the mixture in the second stage, and about 10% synthetic responses for mathematics, code and creative writing are added in the third"
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: always
distilled-from:
review: draft
---

**MiMo-7B** is Xiaomi's family of dense decoder-only Transformer language models trained from scratch for reasoning tasks, released with open weights in April 2025; this entry describes **MiMo-7B-RL**, the reinforcement-learning model of the released `XiaomiMiMo/MiMo-7B-RL` checkpoint. Its 36 blocks of width 4,096 use [[Grouped-query attention]] with 32 query heads of dimension 128 and 8 key-value heads, a feed-forward block of width 11,008 under the [[SwiGLU]] activation, pre-normalization with [[RMSNorm]], [[RoPE]] position embeddings and [[Residual connection|residual connections]], and the model is trained with an additional Multi-Token Prediction objective, with one MTP layer during pre-training and two fine-tuned copies of it for speculative decoding. MiMo-7B-Base was pre-trained on 25 trillion tokens of web pages, academic papers, books, programming code and synthetic reasoning data in three stages, the last of which raises the context from 8,192 to 32,768 tokens, with [[AdamW]], a linear warmup of the learning rate to 1.07e-4 over 84 billion tokens, a constant phase, a cosine decay to 3e-5, a second constant phase and a final cosine decay to 1e-5. MiMo-7B-RL is a supervised fine-tune of the base model followed by [[Group relative policy optimization]] on 130,000 verifiable mathematics and code problems, with a test-difficulty-driven code reward, dynamic sampling, a raised upper clip bound and no KL term, and the report says it surpasses OpenAI o1-mini on mathematics, code and general reasoning.

```quote
MiMo-7B follows the general decoder-only Transformer architecture (Vaswani et al., 2017; Radford et al., 2018), and consists of Grouped-Query Attention (GQA, Ainslie et al. 2023), pre-RMSNorm (Zhang and Sennrich, 2019), SwiGLU activation (Dauphin et al., 2017) and Rotary Positional Embedding (RoPE, Su et al. 2024), similar to Llama (Touvron et al., 2023; Grattafiori et al., 2024) and Qwen (Yang et al., 2024). [...] We set the number of Transformer layers to 36 and the hidden dimension to 4,096. The intermediate hidden dimension of FFN is set to 11,008. The number of attention heads is 32 and there are 8 key-value groups.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Section 2.3 of the report on the depth, the width, the feed-forward width, the query heads and the key-value groups, and it gives the head dimension of 128, the vocabulary of 151,680 tokens, a maximum of 32,768 positions, untied input and output embeddings, a rotary base of 640,000 and one next-token-prediction layer. It sets `use_sliding_window` to false, so every layer attends over the whole context.
- The report gives no total parameter count and the configuration does not count the parameters. The [repository record](https://huggingface.co/api/models/XiaomiMiMo/MiMo-7B-RL) of the release counts 7,833,409,536 parameters in all, including the single MTP layer, and the [model card](https://huggingface.co/XiaomiMiMo/MiMo-7B-RL) displays 8 billion; the name of the model says 7B. The entry gives the exact count of the released tensors.
- Every feed-forward block is dense, so every parameter acts on each token and `active-parameters` is left empty rather than repeating `parameters`; the report uses no mixture of experts, and `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- The report does not state the training precision. The configuration's `torch_dtype` is bfloat16, which is the format of the released weights, not necessarily of the training run, so `precision` is left empty.
- The report gives a batch size that is warmed up linearly to 2,560 over the first 168 billion tokens and held at 2,560 for the rest of the first two stages, and 640 in the third, without a unit; `batch-size` is left empty because the unit is not stated.
- The report describes the schedule as a linear warmup from 0 to 1.07e-4 over the first 84 billion tokens, a constant phase at 1.07e-4 for 10.2 trillion tokens, a cosine decay to 3e-5 over 7.5 trillion tokens, a constant phase at 3e-5 through the second stage and the first 1.5 trillion tokens of the third, and a cosine decay to 1e-5 over the final 500 billion tokens. It does not name the schedule; the entry names [[Warmup-stable-decay]], whose rule is a warmup, a constant stage and a decay, run here twice with a cosine decay.
- The report states no normalization of queries and keys before their product, so `qk-norm` is left empty.
- `post-training` names [[Group relative policy optimization]], the reinforcement-learning stage; the supervised fine-tuning before it has no entry in the families that the property takes. The report's recipe removes the KL loss, filters prompts with pass rates 0 and 1, raises the upper clip bound, and adds a test-difficulty-driven code reward and re-sampling of easy problems.
- The paper describes a series: MiMo-7B-Base, MiMo-7B-SFT, MiMo-7B-RL-Zero and MiMo-7B-RL. The entry describes MiMo-7B-RL, the checkpoint whose configuration and weights the planned page names, and the report's later MiMo-7B-RL-0530 extends it with 6M SFT samples and a 48K generation budget.
- The released weights were uploaded to Hugging Face on 29 April 2025, and the first version of the report is dated 12 May 2025; the entry gives April as the release month.
- The report describes the model only as a reasoning model and reports no mode in which it answers without a long chain of thought, so `reasoning-mode` is always.
