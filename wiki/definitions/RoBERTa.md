---
type: definition
kind: object
family: trained-model
aliases: [roberta-large, RoBERTa large]
summary: "Meta's robustly optimized BERT of 2019 — the BERT-large architecture retrained longer, with bigger batches, more data, dynamic masking and no next-sentence prediction — on Hugging Face as FacebookAI/roberta-large."
axis: architecture
source: "[[liu2019roberta]]"
locator: "Section 5, Table 4 and Table 9"
# Release
developer: Meta
released: "2019-07"
open-weights: yes
license: mit
modalities: [text]
config: https://huggingface.co/facebookAI/roberta-large/raw/main/config.json
# Size
parameters: 355e6
active-parameters:
layers: 24
width: 1024
ffn-width: 4096
head-dimension: 64
attention-heads: 16
key-value-heads:
vocabulary: 50265
context-length: 514
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
qk-norm:
# Feed-forward
activation: "[[GELU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[Adam]]"
schedule: "[[Linear warmup]]"
batch-size: "8K sequences of 512 tokens"
precision:
multi-token-prediction:
data: "160 GB of text from five English corpora: BookCorpus plus English Wikipedia (16 GB), CC-News (76 GB after filtering), OpenWebText (38 GB) and Stories (31 GB)"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**RoBERTa** (Robustly optimized BERT approach) is a [[Transformers|Transformer]] encoder for pre-trained language representations, built on [[BERT]] and trained by masked language modelling with the masking pattern regenerated every time a sequence is fed to the model, without the next-sentence prediction loss, on inputs of full sentences packed to 512 tokens. This entry is the released `roberta-large` checkpoint, which the paper gives as the BERT-large architecture — $L = 24$ blocks, hidden size $H = 1024$, 16 attention heads of dimension 64 and 355M parameters — with a byte-level BPE vocabulary of 50K units. What the paper changes about BERT's pre-training is the recipe, not the architecture: longer training (500K steps over 160 GB, against the 1M steps at a batch of 256 sequences that the paper says are equivalent in cost to 31K steps at a batch of 8K; BERT's training data it gives as 16 GB of BookCorpus plus English Wikipedia), batches of 8K sequences, five corpora totalling 160 GB of text instead of two, dynamic masking, and the removal of the next-sentence prediction loss; the paper reports that this configuration reaches 88.5 on the public GLUE leaderboard and state-of-the-art results on four of the nine GLUE tasks, matching the state of the art on SQuAD and RACE. The weights were released by Facebook AI together with the fairseq code and are fine-tuned per task, as BERT is.

```quote
To help disentangle the importance of these factors from other modeling choices (e.g., the pretraining objective), we begin by training RoBERTa following the BERT${}_{\textsc{large}}$ architecture ($L=24$, $H=1024$, $A=16$, 355M parameters).
We pretrain for 100K steps over a comparable BookCorpus plus Wikipedia dataset as was used in Devlin et al. (2019).
We pretrain our model using 1024 V100 GPUs for approximately one day.
```

## Remarks

- The numbers of the size come from the two sources the repository points to, and they agree where they overlap. The paper reports the large configuration as 24 layers, hidden size 1024, 16 heads, a feed-forward inner hidden size of 4096 and an attention head size of 64 (Table 9), and 355M parameters (Section 5); the published configuration file `facebookAI/roberta-large` gives `num_hidden_layers = 24`, `hidden_size = 1024`, `intermediate_size = 4096`, `num_attention_heads = 16` and `hidden_act = gelu`. The configuration gives no head dimension; the entry takes 64 from the paper's Table 9.
- The configuration gives the vocabulary as 50,265 tokens and the maximum position embedding as 514, where the paper says a byte-level BPE vocabulary of 50K units and pre-trains with sequences of at most 512 tokens (Section 4.4 and Section 3.1). The entry takes the configuration's numbers, the vocabulary and the context of the released weights.
- The Hugging Face model card of the released checkpoint says the model has 0.4B parameters, against the paper's 355M; the entry takes the paper's number, which the released weights confirm.
- The blocks are those of a Transformer encoder: [[Multi-head attention]] in every block, [[Layer normalization (definition)]] after each block's residual addition, a [[Residual connection]] around it, a position-wise feed-forward network of width 4096 with the [[GELU]] activation, and positions told by learned absolute position embeddings; the paper says RoBERTa matches the architecture of BERT-large (Table 4), whose blocks are these ([[BERT]]).
- The pre-training uses [[Adam]] with moment decay rates 0.9 and 0.98, an epsilon of 1e-6, L2 weight decay of 0.01, a peak learning rate of 4e-4 after a warmup over the first 30K steps and a linear decay after it (Table 9); the entry links [[Linear warmup]] for the warmup, as for [[BERT]], and the decay is linear in the paper's words. The batch is 8K sequences of 512 tokens for 500K steps (Table 9); the paper reports 1024 V100 GPUs for approximately one day for the initial 100K-step run, and gives no GPU count for the 500K-step run.
- The paper does not state a number of training tokens, only the 160 GB of text and the number of steps, so `training-tokens` is left empty. It says the training used "mixed precision floating point arithmetic" without naming the number format, and the fairseq configuration of the example enables fp16; `precision` is left empty. It does not state whether the input and output embeddings share their weights, a QK-norm, or where the normalization stands relative to each block; those properties are left empty. The released checkpoint ties the output embedding to the input embedding, but no cited source states it.
- The paper gives the release as "We release our models and code" with the fairseq repository (July 2019); the arXiv submission is 26 July 2019, so `released` is 2019-07. The model card gives the licence as MIT and the weights as downloadable, so `license` is mit and `open-weights` is yes; the paper's authors are at Facebook AI, and the hub names the model as Meta's, so `developer` is Meta.
- `post-training` is left empty: the paper fine-tunes the pretrained model per task on GLUE, SQuAD and RACE (Section 6), which is not post-training of the base model, and the catalogue has no entry for supervised fine-tuning to name. `reasoning-mode` and `distilled-from` are left empty: the paper describes neither.
- No figure of this wiki plots a released model's data or scores, so the page shows none.