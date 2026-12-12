---
type: definition
kind: object
family: trained-model
summary: "Microsoft's 1.3-billion-parameter open-weight code model of September 2023, pretrained on filtered code and GPT-3.5 synthetic textbooks and finetuned on synthetic exercises, reaching 50.6% pass@1 on HumanEval."
axis: architecture
source: "[[gunasekar2023textbooks]]"
locator: "Section 2.3; the configuration and the modelling file of the released weights; the model card (`microsoft2023phi1card`)"
# Release
developer: Microsoft
released: "2023-09-10"
open-weights: yes
license: MIT
modalities: [code, text]
config: https://huggingface.co/microsoft/phi-1/raw/main/config.json
# Size
parameters: 1300000000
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
connection:
# Pretraining
training-tokens: 5.0e10
optimizer: "[[AdamW]]"
schedule:
batch-size: "1024 sequences for pretraining, 256 for finetuning (effective batch sizes, including data parallelism and gradient accumulation)"
precision: fp16
multi-token-prediction:
data: "CodeTextbook: a filtered subset of The Stack and StackOverflow of about 6B tokens (a language-model classifier trained on GPT-4 annotations) plus a synthetic textbook dataset of under 1B tokens of GPT-3.5-generated Python textbooks; the model card counts these as 54B tokens with 7B unique."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Phi-1** is Microsoft's 1.3-billion-parameter decoder-only Transformer for Python coding, released on 10 September 2023 with open weights under the MIT licence, which reaches 50.6% pass@1 on HumanEval and 55.5% on MBPP after finetuning on synthetic exercises. Its 24 blocks of width 2,048 place [[Multi-head attention]] and the feed-forward block in parallel on the same normalized input, following CodeGen, PaLM and GPT-NeoX, and the paper computes the attention with the [[FlashAttention]] implementation of multi-head attention: the configuration of the released weights gives 32 query heads and 32 key and value heads of dimension 64 (the paper says the model does not use multi-query attention), a feed-forward width of 8,192 with the [[GELU]] activation (the configuration's `gelu_new`), [[Layer normalization (definition)|layer normalization]] before each sub-block, no normalization of the queries and keys, and untied input and output embeddings over a vocabulary of 51,200 tokens, the tokenizer of codegen-350M-mono the paper names; positions enter through [[RoPE]] applied to 32 of the 64 dimensions of each head, with base frequency 10,000, and the model is made for a context of 2,048 tokens. The model was trained with next-token prediction loss at sequence length 2,048 in fp16 with the [[AdamW]] optimizer, attention and residual dropout of 0.1, and 8 Nvidia A100 GPUs with DeepSpeed, for under four days of pretraining to obtain phi-1-base and 7 further hours of finetuning to obtain phi-1. Pretraining ran on CodeTextbook — a filtered subset of The Stack and StackOverflow of about 6B tokens, selected by a language-model classifier trained on GPT-4 annotations of educational value, and a synthetic textbook dataset of under 1B tokens of GPT-3.5-generated Python textbooks — with an effective batch size of 1,024 sequences, a maximum learning rate of $10^{-3}$ with 750 steps of warmup and weight decay $0.1$; the checkpoint at 24,000 steps of a 36,000-step run, about eight epochs over the data and a little over 50 billion tokens seen, is phi-1-base. Phi-1 then finetuned phi-1-base for 6,000 steps on CodeExercises, fewer than 180 million tokens of GPT-3.5-generated exercises and solutions with an effective batch size of 256, a maximum learning rate of $10^{-4}$ and 50 steps of warmup, and the finetuning unlocked the use of external libraries such as Pygame and Tkinter that the finetuning data does not contain.

```quote
We use a decoder only transformer [VSP+17] model using the FlashAttention implementation of multi-head attention (MHA) [DFE+22]. We also use MHA and MLP layers in parallel configuration [...] The architecture for our 1.3B parameter phi-1 model consists of 24 layers, hidden dimension of 2048, MLP-inner dimension of 8192, and 32 attention heads of dimension 64 each. [...] We also use a rotary position embedding [SLP+21] with rotary dimension 32. [...] We also use the same tokenizer as codegen-350M-mono [NPH+22].
```

## Remarks

- The numbers of the architecture are those of the paper (Section 2.3) and of the configuration file of the released weights on Hugging Face, which agrees with the paper wherever both speak: 24 layers, a width of 2048, an MLP-inner dimension of 8192, 32 attention heads of dimension 64, and rotary embeddings of rotary dimension 32, which the configuration states as `partial_rotary_factor` 0.5, half of each head's 64 dimensions. The configuration adds what the paper does not state: a vocabulary of 51,200 tokens, a rotary base frequency of 10,000, `gelu_new` activations, no query-key normalization (`qk_layernorm: false`), and untied input and output embeddings. The paper names the tokenizer of codegen-350M-mono and gives no vocabulary size. The released tokenizer files carry 50,257 base tokens with ids 0 to 50,256 and 38 added tokens with ids 50,257 to 50,294, and the embedding matrix and the output layer have 51,200 rows; the entry reads the 51,200 as that tokenizer padded to the configuration's `vocab_size`, which is the entry's own reading, as no source states it. The configuration states `num_key_value_heads: null`; the entry reads `key-value-heads: 32` from the paper's "do not use [...] Multi-Query-Attention", with the `null` standing for "no separate count, plain multi-head attention". The `null` is not the configuration's first word: the revision of 2023-11-09 that introduced the `PhiForCausalLM` architecture stated no separate key and value head count (`n_head_kv: null`), the revision of 2024-01-05 that restated the configuration stated `num_key_value_heads: 32`, and the field has been `null` since 2024-01-08. The entry reads the configuration of the current main, the `PhiForCausalLM` architecture with a float32 `torch_dtype`, as the released weights, which it describes; the 2023 release carried the `MixFormerSequentialForCausalLM` architecture and a float16 `torch_dtype`, as the remark below tells.
- The parallel placement of the attention and feed-forward sub-blocks, which the paper states, is read as `norm-placement: pre`: the released implementation, first the `MixFormerSequentialForCausalLM` of the repository and then the `PhiForCausalLM` architecture of transformers, applies one layer normalization to the block's input and feeds the normalized input to both sub-blocks in parallel. The paper never uses the word "pre"; the reading is the entry's, grounded in the released implementation. `connection` is left empty: neither the paper nor the implementation names the form of the residual connection beyond summing the sub-blocks with the block's input, which is the ordinary residual connection every [[Residual connection]] entry takes for granted.
- The parameter count is the paper's "1.3B"; the safetensors files of the repository hold 1,418,270,720 parameters, which the Hugging Face page reports. The model card says the model was trained on 54B tokens with 7B unique tokens, over six days on 8 A100 GPUs, and states nothing of what the 54B counts; the paper says the pretraining run saw "a little over 50B total training tokens" (about eight epochs over CodeTextbook at the checkpoint phi-1-base takes) and that pretraining plus finetuning took under four days and 7 hours. `training-tokens` records the paper's figure for the pretraining run; the card's 54B does not reconcile with the paper's little over 50B in total, and no source says what the card's figure counts.
- The schedule property is left empty: the paper says "linear-warmup-linear-decay learning rate schedule" but states no end learning rate and no fraction of training over which the decay runs, and neither [[Linear warmup]] nor [[Linear decay]] alone names what it ran, as with [[Phi-4]]. The numbers behind it are in the body: a maximum learning rate of $10^{-3}$ with 750 steps of warmup for pretraining, and $10^{-4}$ with 50 steps of warmup for finetuning.
- `post-training` is left empty: phi-1 is phi-1-base finetuned on the CodeExercises dataset, supervised fine-tuning, which has no entry of the catalogue; the method is named in the body and in the summary. `reasoning-mode`, `distilled-from`, the expert properties and `dense-layers` are left empty: the model is dense, the paper states no expert counts and no distillation, and the synthetic data are generated by GPT-3.5, which the paper names as the generator of the textbooks and exercises but not as a teacher of the model. `multi-token-prediction` is left empty: the paper states next-token prediction loss and never states whether more than the next token is predicted. `layer-pattern` is left empty: every block has the same token mixer.
- The paper gives no release date, licence, precision of the released checkpoint or key and value head count; the model card and repository give the licence (MIT), the release date (10 September 2023) and the configuration. The original repository at release carried a "Research License" and a float16 `torch_dtype` under the `MixFormerSequentialForCausalLM` architecture; the repository later moved to the `PhiForCausalLM` architecture, an MIT licence and a float32 `torch_dtype`. `precision: fp16` is what the paper and the model card state for the training, and is not the storage format of the released weights.
- No figure of this wiki plots a released model's data or scores, so the page shows none.