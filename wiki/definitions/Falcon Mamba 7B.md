---
type: definition
kind: object
family: trained-model
summary: "The Technology Innovation Institute's 7.27-billion-parameter base language model of 2024 built purely on the Mamba architecture, with no attention layers, pretrained on 5.8 trillion tokens and released with open weights."
axis: architecture
source: "[[zuo2024falconmamba]]"
locator: "Table 1; Section 3.1; Section 5.2"
# Release
developer: Technology Innovation Institute
released: "2024-07"
open-weights: yes
license: Falcon Mamba 7B TII License
modalities: text
config: https://huggingface.co/tiiuae/falcon-mamba-7b/raw/main/config.json
# Size
parameters: 7.27e9
active-parameters: 7.27e9
layers: 64
width: 4096
ffn-width: 8192
head-dimension:
attention-heads:
key-value-heads:
vocabulary: 65024
context-length: 8192
tied-embeddings: false
# Attention
token-mixer: "[[Mamba]]"
layer-pattern: Mamba in every block
positional-encoding:
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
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
training-tokens: 5.8e12
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "2048 sequences, ramped up from 128 over the first 50 billion training tokens"
precision: bf16
multi-token-prediction:
data: "Mostly Falcon2-11B data, with web data mainly from RefinedWeb, curated data (books, scientific publications, patents, conversations), code from The Stack, math from Proof-Pile-2, and in the decay stage Fineweb-Edu, Cosmopedia and a small portion of multitask instruction data; multilingual data excluded, with the Falcon tokenizer"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Falcon Mamba 7B** is the Technology Innovation Institute's base language model of July 2024 built purely on the [[Mamba]] architecture, with no attention layers: its token mixer is a selective state-space recurrence in every one of its 64 blocks of width 4096, whose input projections expand the residual stream to two vectors of width 8192, of which one passes through a short causal convolution and the selective state-space model with state dimension 16 per channel and the other through the [[SiLU]] activation, the two are multiplied entrywise, and the product is projected back to the width of the residual stream; the report's words for what is particular about it are that it is the first competitive attention-free 7B language model, that it surpasses Transformer models of a similar scale on the Hugging Face Leaderboards, and that its memory cost and throughput stay constant with the context length. The input and output embeddings are untied over a 65024-token vocabulary, [[RMSNorm]] layers are added after B, C and Δ of each block — the input, output and step-size parameters of the state-space model — to stabilize training, and it was pretrained on 5.8 trillion tokens with [[AdamW]] under the [[Warmup-stable-decay]] schedule, in bfloat16 as the model card and the configuration of the released weights state, on web, code, math and curated data, mostly the data of Falcon2-11B with its web data mainly from RefinedWeb; the released weights hold 7,272,665,088 parameters, and every one of them acts on every token, so the active count equals the total.

```quote
In this technical report, we present Falcon Mamba 7B, a new base large language model based on the novel Mamba architecture. Falcon Mamba 7B is trained on 5.8 trillion tokens with carefully selected data mixtures. [...] We introduce Falcon Mamba 7B [...] a base (pre-trained) model with pure mamba architecture design, and the first State Space Language Model (SSLM) in the FalconLLM series. [...] The Falcon-Mamba-7B models, including the pre-decay checkpoint, are made available under the Falcon Mamba 7B TII License [...] a permissive Apache 2.0-based software license which includes an acceptable use policy [...] that promotes the responsible use of AI.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, `https://huggingface.co/tiiuae/falcon-mamba-7b/raw/main/config.json`, which agrees with Table 1 of the report on the depth (64 layers, `num_hidden_layers`), the width (4096, `hidden_size`), the state dimension (16, `state_size`), the vocabulary (65024, `vocab_size`) and the untied embeddings (`tie_word_embeddings: false`). The expansion factor is the one number on which they disagree: Table 1 gives it as 2, and the configuration's `expand` is 16, which is not that factor — in the Mamba configuration class `intermediate_size` is `expand` times `hidden_size`, which would give 65536, while the released weights hold an input projection of 16384 rows, twice 8192, and the entry reads the report's factor 2 as the width of the block's two projected vectors, 8192 each, which the configuration's `intermediate_size` states; the entry reads `ffn-width` as that 8192. The `hidden_act` of `silu` is the activation of the gated branch of the block, which the [[Mamba]] entry describes; the entry names [[SiLU]].
- The model has no attention layers, so `head-dimension`, `attention-heads` and `key-value-heads` are left empty: the source states nothing for them. The report says of Mamba that "the sequence length is not a part of Mamba architecture"; `context-length` records the 8192 of the last training stages, which the report gives as the length up to which the model was trained and which the model card states as its sequence length; the configuration states none.
- The positional encoding is left empty: the Mamba block carries no positional encoding of its own, and no source states one for this model. `qk-norm` is left empty: the model has no queries or keys. `norm-placement` is left empty: the report places [[RMSNorm]] layers after B, C and $\Delta$ of each block — the input, output and step-size parameters of the state-space model — which is not one of the positions the property records.
- `active-parameters` equals `parameters`: the model has no routed experts and every parameter acts on every token. The report states no per-block composition; the released weights show what each layer holds — an input projection (`in_proj.weight`), a selective projection (`x_proj.weight`), a step-size projection (`dt_proj.weight`), a depthwise convolution (`conv1d`), the state-space parameters (`A_log`, `D`) and an output projection (`out_proj.weight`) — none of them an expert parameter. The configuration's `time_step_rank: 256` is the low-rank projection of the step size, not a mixture of experts.
- The training numbers are those of Section 3.1 of the report: [[AdamW]] with the momentum parameters 0.9 and 0.95, the numerical-stability constant 1e-8 and weight decay 0.1; the [[Warmup-stable-decay]] schedule with a warmup of one billion tokens, a peak learning rate of $6.4\times 10^{-4}$ and an exponential decay to a two hundred and fifty-sixth of it; a batch size ramped from 128 to 2048 over the first 50 billion tokens; and 256 H100 GPUs. `batch-size` records the maximum of 2048; the report gives it without a unit, and the entry reads it as sequences, as the model card's table of hyperparameters does with its "Batch size 2048" beside the sequence length of 2048 to 8192 of the training stages. `precision` is the bfloat16 of the model card's table of hyperparameters and of the configuration's `torch_dtype`; the report states no precision for training, its only precision being the float32 of the evaluation of Section 4.2. `training-tokens` is the 5.8 trillion of the Abstract.
- `released` is the month the weights became public: the Hugging Face repository `tiiuae/falcon-mamba-7b` was created on 17 July 2024 and its first commits, adding the README, are of 24 July 2024; the model was announced with the Hugging Face blog post of 12 August 2024 under the Falcon Mamba 7B TII License; the technical report itself is on arXiv from 7 October 2024. `post-training` is left empty: the report describes no post-training of the released base model, and the catalogue has no entry of the families `rl-algorithm` or `loss` for the supervised fine-tuning of the separate instruction-tuned variant. `reasoning-mode` and `distilled-from` are left empty: the report says nothing of either.
- The tokenizer is the Falcon tokenizer of the Falcon series, unchanged (Section 3.2); the report cites it as Almazrouei et al. 2023, which the wiki has as [[almazrouei2023falcon]], and the entry links that note.
- `multi-token-prediction` is left empty: the model card says the model is trained on a causal language modeling task, to predict the next token ("Model Architecture and Objective"), and no source states a multi-token prediction objective.
