---
type: definition
kind: object
family: trained-model
summary: "Tsinghua University and Zhipu.AI's open bilingual 130-billion-parameter model of 2022, on Hugging Face as THUDM/glm-130b."
axis: architecture
source: "[[zeng2022glm]]"
locator: "Abstract; Sections 1-2.3 and 3; Appendices B.1, C.13 and F; Table 11"
# Release
developer: "Tsinghua University and Zhipu.AI"
released: "2022-08"
open-weights: yes
license: "GLM-130B License (non-commercial research)"
modalities: text
config: https://huggingface.co/THUDM/glm-130b/raw/main/config.json
# Size
parameters: 1.3e11
active-parameters:
layers: 70
width: 12288
ffn-width: 32768
head-dimension: 128
attention-heads: 96
key-value-heads:
vocabulary: 150000
context-length: 2048
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[DeepNorm]]"
norm-placement: post
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 4e11
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "4,224 sequences of 2,048 tokens (8.65 M tokens)"
precision: [fp16, fp32]
multi-token-prediction:
data: "1.2T tokens of the English Pile (train split), 1.0T tokens of Chinese WudaoCorpora and 250G of Chinese web text (online forums, encyclopedias and question answering), a balanced composition of English and Chinese content."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GLM-130B** is Tsinghua University and Zhipu.AI's bilingual (English and Chinese) dense language model of 130 billion parameters, built on the General Language Model rather than a GPT-style decoder: its attention is bidirectional over the uncorrupted context and it is trained by autoregressive blank infilling, in which spans of the input are replaced by a mask token and recovered autoregressively, with the corrupted spans visible to one another according to a randomly sampled permutation of their order ([[zeng2022glm]], Abstract; Section 2.1). It has 70 transformer blocks of width 12,288, 96 attention heads of width 128 and feed-forward blocks of width 32,768 with [[GeGLU]], [[RoPE|rotary position embeddings]], [[DeepNorm]] post-normalization and [[Residual connection|residual connections]], a 150,000-token icetk vocabulary of which 130,000 are used for text, and a context of 2,048 tokens (Sections 2.1 and 2.3; Appendix B.1). It was pretrained for 400 billion tokens, 95% by self-supervised blank infilling and 5% by multi-task instruction pre-training, with [[AdamW]], a learning rate warmed up to 8e-5 over the first 0.5% of samples and then decayed by a tenfold [[Cosine decay|cosine schedule]], FP16 in the forward and backward passes with an FP32 optimizer state, and the gradient of the embedding layer shrunk by a factor of 0.1 for stability (Sections 2.2 and 3; Table 11). The weights are released under the GLM-130B License, which permits non-commercial research use only.

```quote
Specifically, GLM-130B is a bilingual (English and Chinese) bidirectional dense model with 130 billion parameters, pre-trained over 400 billion tokens on a cluster of 96 NVIDIA DGX-A100 (8$\times$40G) GPU nodes between May 6 and July 3, 2022. Instead of using the GPT-style architecture, we adopt the General Language Model (GLM) algorithm (Du et al., 2022) to leverage its bidirectional attention advantage and autoregressive blank infilling objective.
```

## Remarks

- The architecture numbers are those of Table 11 of the report, which gives the model's full training configuration: 70 layers, hidden size 12,288, feed-forward hidden size 32,768 and 96 attention heads ([[zeng2022glm]], Section 2.3 and Table 11). The configuration file of the released weights is gated, so it could not be read directly; the public `configs/model_glm_130b.sh` of the repository, which the README says to point at the downloaded checkpoint, agrees with Table 11 on all of these numbers except the embedding size (https://github.com/THUDM/GLM-130B/blob/main/configs/model_glm_130b.sh). A reader with access can also check them in the gated file at the address in `config`.
- `head-dimension` is the hidden size divided by the number of attention heads, $12{,}288/96 = 128$. `key-value-heads` is left empty because neither the report nor the configuration states a separate key-value head count.
- `parameters` carries the report's 130 billion, which it states throughout and never counts exactly. `active-parameters` is left empty because the model is dense: every parameter acts on every token. `tied-embeddings` is left empty because neither the report nor Table 11 says whether the input embedding and the output layer share their weights.
- The report says that the feed-forward blocks use a gated linear unit with the GELU activation, which is [[GeGLU]], that the positional encoding is RoPE and that the normalization is DeepNorm with Post-LN placement (Sections 2.1 and 2.3; Appendix B.3). The residual connection is the one of the DeepNorm formula, in which a layer normalization follows the sum of the scaled input and the output of the sublayer (Section 2.1).
- The vocabulary is the 150,000 of the icetk tokenizer; the report says that the first 20,000 tokens are image tokens and that GLM-130B uses the remaining 130,000 for text, adding five special tokens (Appendix B.1). The tokenizer's vocabulary size is 150,000, so `vocabulary` carries it. The public configuration's `--vocab-size` of 150,528 is the padded size of the embedding matrix: it is 150,000 rounded up to the next multiple of the 768 that Table 11's `make_vocab_size_divisible_by` names.
- `batch-size` is the global batch size of 4,224 samples that the run ramps to from 192, each of the fixed sequence length 2,048, which is $4{,}224 \times 2{,}048 = 8{,}650{,}752$ tokens (Section 2.3; Table 11). The report does not give the unit of the batch size in that sentence; the configuration's `micro_batch_size` of 1 with `seq_length` 2,048 makes it sequences.
- The report's pre-training recipe has no supervised fine-tuning or reinforcement learning from human feedback stage. The fine-tuning it does report is a P-Tuning v2 experiment on SuperGLUE (Appendix C.13): full-parameter fine-tuning overfitted within a single epoch, so the authors tuned 0.1% to 3% of the parameters, which is an evaluation rather than a post-training stage. `post-training`, `reasoning-mode` and `distilled-from` are therefore left empty. It is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and every layer uses the same multi-head attention, so `layer-pattern` is empty too.
- `released` is the month of the project's announcement of 4 August 2022, which says that the model checkpoints and code are publicly available (https://keg.cs.tsinghua.edu.cn/glm-130b/posts/glm-130b/). `open-weights` is yes because the weights are distributed from the repository, through a request form; the licence of the weights is the GLM-130B License, which allows use solely for non-commercial research (https://github.com/THUDM/GLM-130B/blob/main/MODEL_LICENSE), while the repository's code is under Apache-2.0.
