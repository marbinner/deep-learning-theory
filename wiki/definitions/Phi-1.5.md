---
type: definition
kind: object
family: trained-model
summary: "Microsoft's 1.3-billion-parameter open-weight language model of September 2023, trained from random initialization for 150B tokens on a 30B-token dataset almost entirely of synthetic textbook-like data, with no instruction tuning or RLHF."
axis: architecture
source: "[[li2023textbooks2]]"
locator: "Sections 2.1–2.3 and the Remark after Section 2.4; the configuration of the released weights; the model card (`microsoft2023phi15card`)"
# Release
developer: Microsoft
released: "2023-09-10"
open-weights: yes
license: MIT
modalities: [text, code]
config: https://huggingface.co/microsoft/phi-1_5/raw/main/config.json
# Size
parameters: 1.3e9
active-parameters:
layers: 24
width: 2048
ffn-width: 8192
head-dimension: 64
attention-heads: 32
key-value-heads: 32
vocabulary: 51200
context-length: 2048
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: false
# Feed-forward
activation: "[[GELU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Parallel attention and feed-forward]]"
# Pretraining
training-tokens: 1.5e11
optimizer: "[[Adam]]"
schedule:
batch-size: "2048 (the report's batch size, with no unit)"
precision: fp16
multi-token-prediction:
data: "A 30B-token dataset: phi-1's training data of 7B tokens (about 6B tokens of filtered code from The Stack and StackOverflow and under 1B tokens of GPT-3.5-generated Python textbooks) plus roughly 20B tokens of newly created synthetic textbook-like NLP data seeded by 20K selected topics, generated with web samples in the prompts; the only non-synthetic part is the 6B tokens of filtered code. Trained for 150B tokens, 80% from the new synthetic data and 20% from phi-1's training data."
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**Phi-1.5** is Microsoft's 1.3-billion-parameter open-weight decoder-only Transformer language model, released on 10 September 2023 and now under the MIT licence, trained from random initialization for 150B tokens on a 30B-token dataset that consists almost exclusively of synthetically generated "textbook-like" data: the training data are phi-1's 7B tokens, of which about 6B are filtered code from The Stack and StackOverflow and under 1B are GPT-3.5-generated Python textbooks, plus roughly 20B tokens of new synthetic NLP data seeded by 20K selected topics, and the training mixes 80% of the new synthetic data with 20% of phi-1's data over the 150B tokens seen. Its 24 blocks have a width of 2,048 and a feed-forward width of 8,192, with 32 query heads and 32 key and value heads of dimension 64, a vocabulary of 51,200 tokens and a context of 2,048 tokens; the architecture is the one the phi-1 paper states for phi-1 — the report says it is exactly the same — in which [[Multi-head attention]] and the feed-forward block are applied to the same normalized input and their outputs are added to the residual, the [[Parallel attention and feed-forward]] arrangement, with [[Layer normalization (definition)|layer normalization]] before each sub-block, [[GELU]] activations, no normalization of the queries and keys, and untied input and output embeddings. Positions enter through [[RoPE]] applied to 32 of the 64 dimensions of each head, with base frequency 10,000, as in phi-1. Training used a constant learning rate of $2 \times 10^{-4}$ with no warmup, weight decay $0.1$, the [[Adam]] optimizer with momentum parameters $0.9$ and $0.98$ and epsilon $10^{-7}$, fp16 with DeepSpeed ZeRO Stage 2 and batch size 2,048; the model card gives 32 A100-40G GPUs and 8 days of training. The report stresses that neither phi-1.5 nor its web-data variants phi-1.5-web-only and phi-1.5-web underwent instruction finetuning or RLHF: the released weights are the raw base model, which the report open-sourced as a small model for research on in-context learning, hallucinations and toxicity, and it reports common sense reasoning results comparable to models five times its size and coding results that outperform all the listed models, Llama-65B among them.

```quote
We follow the “Textbooks Are All You Need” approach, focusing this time on common sense reasoning in natural language, and create a new 1.3 billion parameter model named phi-1.5, with performance on natural language tasks comparable to models 5x larger, and surpassing most non-frontier LLMs on more complex reasoning tasks such as grade-school mathematics and basic coding.
```

## Remarks

- The report states the architecture only through its identity with phi-1: "exactly the same as our previous model phi-1", a Transformer with 24 layers, 32 heads of dimension 64, rotary embedding with rotary dimension 32 and context length 2048 (Section 2.1). The numbers of the architecture are therefore read from the configuration file of the released weights at the address in `config`, which agrees with the report and with the phi-1 paper wherever the three speak: 24 layers, a hidden size of 2048, an intermediate size of 8192, 32 attention heads of dimension 64, a rotary dimension of 32 over a context of 2048, `gelu_new` activations, `qk_layernorm: false`, `tie_word_embeddings: false` and a vocabulary of 51,200 tokens. The configuration adds what neither report states: the key and value head count, the base frequency of 10,000, and the separation of query and key-value projections.
- The configuration states `num_key_value_heads: null`. The released implementation reads this as no separate count, plain multi-head attention, in two codes that agree on the reading: the repository's own `modeling_phi.py`, a PhyAGI-style file from the revision of 2023-11-16, builds one fused `Wqkv` projection whose output is `head_dim * (n_head + 2 * n_head_kv)` channels, which at a key and value head count read as 32 is 6,144, three times the hidden size of 2,048; and `PhiAttention` of `transformers` 4.37.0 — the version the model card first names as integrating the model, and the code that replaced the repository's own file on 2024-01-08 — builds separate `q_proj`, `k_proj` and `v_proj` layers, its `PhiConfig` turning the `null` count into the 32 attention heads. Both give 32 key and 32 value heads like the 32 query heads, and the [[Phi-1]] entry reads the count the same way from the same `null`, with the phi-1 paper's statement that phi-1 itself does "not use [...] Multi-Query-Attention (MQA)" — the phi-1.5 report says nothing of multi-query attention. The configuration of the original 10 September 2023 release stated no key and value head count at all, under the `MixFormerSequentialForCausalLM` architecture with parallel attention and feed-forward blocks (`block_cls: "parallel"`); its first uploads stated a float32 `torch_dtype` and the repository carried float16 weights from later the same day, and it later moved to the `PhiForCausalLM` architecture and an MIT licence, and the entry reads the released weights as the repository holds them now.
- The parallel placement of the attention and feed-forward sub-blocks, which both reports state for phi-1, is read as `norm-placement: pre`: the released implementation applies one layer normalization to the block's input, feeds the normalized input to both sub-blocks and sums their outputs with the residual, and applies a final layer normalization after the last block. The `transformers` implementation of the current `PhiForCausalLM` architecture keeps the same arrangement of the projections — separate `q_proj`, `k_proj` and `v_proj` layers that read the `null` key and value head count the same way as the fused `Wqkv` of the repository's PhyAGI-style code did; the reports never use the word "pre", and the reading is the entry's, grounded in the released implementation.
- The head dimension is not a key of the configuration; it follows as the width of 2048 divided by the 32 attention heads, 64, and the report states it as "each head has dimension 64".
- The parameter count is the reports' "1.3 billion"; the safetensors files of the repository hold 1,418,270,720 parameters, which the Hugging Face page reports. The model card gives the training totals: a 30B-token dataset, 150B training tokens, fp16, 32 A100-40G GPUs and 8 days; the report gives the same 30B and 150B tokens and the 80/20 mixture, and no hardware or wall-clock time. `training-tokens` records the 150B that the model was trained for, which the report states and the model card repeats; the 30B-token dataset is the data, entered under `data`.
- The report names the optimizer "Adam" with momentum $0.9, 0.98$ and epsilon `1e-7` and a weight decay of $0.1$, and states no learning-rate schedule beyond the constant rate, so `optimizer: [[Adam]]` and `schedule` is left empty. The paper on phi-1 states AdamW for phi-1's training; the phi-1.5 report does not say whether the weight decay is decoupled, and the entry names no variant it does not state.
- The vocabulary of 51,200 is the configuration's `vocab_size`; the report names the tokenizer of codegen-mono and gives no size. The released tokenizer files carry 50,257 base tokens with ids 0 to 50,256 and 38 added tokens with ids 50,257 to 50,294, and the embedding matrix and the output layer have 51,200 rows; the entry reads the 51,200 as that tokenizer padded to the configuration's `vocab_size`, which is the entry's own reading, as no source states it, as with the [[Phi-1]] entry.
- The release date is the date of the repository's initial commit, 10 September 2023; the data summary card of the repository gives 09-Oct-2023 as the model release date and names the synthetic data generator as gpt-3.5-turbo-0301. The report gives no release date and no licence; the model card and repository give the MIT licence and the configuration.
- `post-training` is left empty: the report states that no model underwent instruction finetuning or RLHF, so there is no post-training method to name; the absence is stated in the body and in `reasoning-mode: none`. `reasoning-mode` is `none` because the model is a base model with no alignment stage, as the report and the model card state. `distilled-from` is left empty: the report states no distillation, and the synthetic data are generated by GPT-3.5, which the data summary card names as the generator but not as a teacher of the model. `multi-token-prediction` is left empty: the model card states a next-word prediction objective and no source states whether more than the next token is predicted. `layer-pattern` is left empty: every block has the same token mixer. The expert properties and `dense-layers` are left empty: the model is dense and no source names a mixture of experts or a count of dense layers. `active-parameters` is left empty: with a dense model no source states it apart from the parameter count.
- `batch-size` records the report's "batch size 2048" with no unit, which the report does not give.
- The report also describes two further models, phi-1.5-web-only and phi-1.5-web, trained on filtered web data to probe the value of web data; they are separate models and have no entries of their own.
- No figure of this wiki plots a released model's data or scores, so the page shows none.
