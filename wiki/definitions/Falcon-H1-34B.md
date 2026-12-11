---
type: definition
kind: object
family: trained-model
summary: "The Technology Innovation Institute's 34-billion-parameter hybrid-head language model, with attention and Mamba-2 state-space layers in parallel in every block, pretrained on about 18T tokens and released with open weights."
axis: architecture
source: "[[zuo2025falconh1]]"
locator: "Section 2, Table 1; Section 3.1; Table 9; Section 4"
# Release
developer: Technology Innovation Institute
released: "2025-05"
open-weights: true
license: Falcon-LLM License
modalities: text
config: https://huggingface.co/tiiuae/Falcon-H1-34B-Instruct/raw/main/config.json
# Size
parameters: 3.36e10
layers: 72
width: 5120
ffn-width: 21504
head-dimension: 128
attention-heads: 20
key-value-heads: 4
vocabulary: 261120
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Mamba-2]]"]
layer-pattern: attention and Mamba-2 in parallel in every block, then the feed-forward block
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SiLU]]"
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.8e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: 26M tokens at 16K context, ramped up over the first ~50GT
precision: bf16
data: FineWeb-filtered English web (about 11T tokens), Common Crawl and curated sources in 17 further languages, curated code, math, and in-house rewritten and synthetic data
# Post-training
post-training: "[[Direct preference optimization]]"
review: draft
---

**Falcon-H1-34B** is the 34-billion-parameter flagship of the Falcon-H1 family of the Technology Innovation Institute, a language model the model card calls a causal decoder-only one, of 72 blocks whose token mixer is a parallel hybrid: grouped-query attention with 20 query heads and 4 key and value heads and a Mamba-2 state-space model with 32 heads and state dimension 256 run in parallel on the same input of every block, their outputs concatenated before the block's output projection, and a gated feed-forward block of width 21504 follows them. The channels of the three blocks are allocated in a ratio of roughly 2:1:5, the rotary position embeddings use the unconventional base of $10^{11}$, and each block is under pre-normalization with [[RMSNorm]] and [[Residual connection]]s, with the input and output embeddings untied. It was pretrained with [[AdamW]] under the [[Warmup-stable-decay]] schedule at a batch of 26M tokens, on about 18T tokens of web, code, math and rewritten and synthetic data according to the budget of Table 1, and post-trained with supervised fine-tuning and [[Direct preference optimization]]; the released weights have 33,642,516,224 parameters.

```quote
Falcon-H1: A Family of Hybrid-Head Language Models Redefining Efficiency and Performance [...] For Falcon-H1, we adopt the parallel formulation as shown in Figure 1. [...] Our parallel hybrid design has the freedom to choose the ratio of attention and SSM channels, and we are able to keep a small share of attention heads for precision while SSMs handle most of the work. [...] Based on the experiment results above, for Falcon-H1 models, we adopted SA_M block configuration with channel allocations roughly following $2:1:5$ ratio, with slight deviation for different model sizes [...] For Falcon-H1 models, we have used an unconventionally high value $b=10^{11}$ of the RoPE base frequency. [...] In this section, we detail the two-stage post-training procedure for our Falcon-H1 models, which consists of Supervised Fine-Tuning (SFT) followed by Offline Reinforcement Learning.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights. It agrees with Table 1 of the report on the depth, the width, the head dimension, the query and key-value heads, the vocabulary and the context length, all stated in the body of the table; the configuration adds the feed-forward width of 21504, which the report gives nowhere, and the caption of Table 1 states the untied input and output embeddings. The one number on which the two disagree is the Mamba-2 scan chunk size, 128 in the configuration where the report's ablation fixed 256; the configuration describes the released weights, and the entry does not list the chunk size.
- The report gives the 34B model its own budget of about 18T tokens in Table 1, and Section 3.1 lists its long-context stages: 60GT at each of 32K and 128K context and 25GT at 256K. Section 3.1 says that the corpus was expanded to more than 20T tokens, of which up to 18T were used for training the family; the entry reads `training-tokens` as 1.8e13 from Table 1's row for the 34B.
- The report states no numerical batch size for the 34B model beyond Table 9, which lists 26M tokens at the 16K context stage, together with the rampup of about 50GT and the warmup of 0.1GT of Section 3.2.4. The report proposes an Effective Power Scheduler alongside the Warmup-stable-decay schedule it ran but does not say which of the two the 34B model used; the entry links the schedule it names for its runs.
- The model has no routed experts, on the entry's reading of its architecture: Table 7 lists the blocks of a Falcon-H1 layer — attention, Mamba-2 and a gated feed-forward block — with no routing among them, and the configuration names no expert parameters. The report states neither, and says nothing of routing or experts for this model; on this reading every parameter acts on every token, and the entry leaves `active-parameters` to the 33.6 billion of `parameters` rather than repeat it. The report says nothing about distillation or about a reasoning mode, and those properties stay empty.
- The two stages of post-training are supervised fine-tuning, for which no entry of the `loss` or `rl-algorithm` families exists yet, and direct preference optimization; the entry links only the second.
- The report gives no QK-norm for the attention blocks and does not say whether the model was trained to predict more than the next token; those properties stay empty.
- The weights were released under the Falcon-LLM License: the Hugging Face repository was created on 1 May 2025, and the report calls the license permissive and open-source. The model card of the released weights counts 33,642,516,224 parameters in bfloat16, against the 33.6 billion of Table 1.