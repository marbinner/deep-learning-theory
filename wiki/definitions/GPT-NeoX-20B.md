---
type: definition
kind: object
family: trained-model
summary: "EleutherAI's 20-billion-parameter dense autoregressive language model of 2022, trained on the Pile and released under the Apache 2.0 licence."
axis: architecture
source: "[[black2022gptneox]]"
locator: "Abstract; Sections 2-3; Table 1"
# Release
developer: EleutherAI
released: "2022-04-07"
open-weights: yes
license: Apache-2.0
modalities: text
config: https://huggingface.co/EleutherAI/gpt-neox-20b/raw/main/config.json
# Size
parameters: 20554567680
active-parameters:
layers: 44
width: 6144
ffn-width: 24576
head-dimension: 96
attention-heads: 64
key-value-heads:
vocabulary: 50257
context-length: 2048
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "approximately 3.15M tokens (1,538 sequences of 2,048 tokens each)"
precision: fp16
multi-token-prediction:
data: "The Pile, over 825 GiB of raw text data from 22 sources, used as it is, with no deduplication"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GPT-NeoX-20B** is EleutherAI's 20-billion-parameter autoregressive language model of 2022, trained on the Pile and released under the Apache 2.0 licence; it was, at the time of the report's submission, to the authors' knowledge the largest dense autoregressive model with publicly available weights ([[black2022gptneox]], Abstract). Its blocks largely follow GPT-3: [[Multi-head attention]] over [[RoPE|rotary position embeddings]] applied to the first quarter of the dimensions of each head, [[GELU]] feed-forward blocks and [[Layer normalization (definition)|layer normalization]], with attention and feed-forward computed in [[Parallel attention and feed-forward|parallel]] and the two layer norms untied, an accident of the code that the report states made no difference to the results (Section 2.1.2). Every layer is dense (Section 2.1.4), the input and output embeddings are untied, and the model was trained for 150,000 steps on a batch of approximately 3.15M tokens (1,538 sequences of 2,048 tokens each) with [[AdamW]] at a learning rate of 0.97e-5, decayed by a [[Cosine decay|cosine decay]] to 10% of its value by the end of training, in fp16, on the Pile used as it is, with no deduplication for this run (Section 3). The report gives 44 layers, a width of 6,144 and 64 heads (Section 2); the configuration file of the released weights and the model card give a feed-forward width of 24,576 and a head dimension of 96, and the tokenizer a vocabulary of 50,257 tokens (Section 3.2).

```quote
We introduce GPT-NeoX-20B, a 20 billion parameter autoregressive language model trained on the Pile, whose weights will be made freely and openly available to the public through a permissive license. [...] It is, to the best of our knowledge, the largest dense autoregressive model that has publicly available weights at the time of submission. [...] We find that GPT-NeoX-20B is a particularly powerful few-shot reasoner and gains far more in performance when evaluated five-shot than similarly sized GPT-3 and FairSeq models.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which agrees with the report on the 44 layers, the width of 6,144 and the 64 attention heads (Section 2), and gives the feed-forward width of 24,576 and the head dimension of 96, which the report does not state; the model card gives the same head dimension. The vocabulary is the tokenizer's 50,257, which the report's Section 3.2 and the model card give, and not the configuration's `vocab_size` of 50,432, the size of the embedding matrix; the entry follows the tokenizer's count, as for BLOOM.
- The report gives 20 billion parameters, of which 19.9 billion are non-embedding parameters (Section 2), and the model card gives the total, 20,554,567,680, which the entry records; the report does not state the number of embedding parameters. The Hugging Face record of the released weights counts 20,554,568,208 float16 elements and 184,549,376 bytes of shared data, a total of 20,739,117,584 elements. `active-parameters` is left empty because the model is dense: every parameter acts on every token.
- The report does not state the number of key and value heads, whether queries and keys are normalized before their product, or the learning-rate schedule of pretraining beyond the cosine decay of Section 3, so `key-value-heads` and `qk-norm` are left empty. It describes all layers as dense (Section 2.1.4), so the mixture-of-experts properties and `dense-layers` are left empty.
- The report's formula for a block, `x + Attn(LN_1(x)) + FF(LN_2(x))` (Section 2.1.2), has each layer normalization reading the input of its sub-block, and the entry reads that as the normalization standing before each block, `norm-placement: pre`; the reading is the entry's, since neither the report nor the configuration names the placement.
- The configuration of the released weights sets `hidden_act` to `gelu_fast`; the report does not name its activation function, and the entry links the catalogue's GELU entry on the configuration's word alone. The rotary embeddings are applied to the first 25% of the embedding dimensions (`rotary_pct` 0.25, Section 2.1.1).
- The report gives no total number of training tokens, only the 150,000 steps and the batch of approximately 3.15M tokens (Section 3); `training-tokens` is therefore left empty. The learning rate of 0.97e-5 is interpolated between the learning rates of GPT-3's 13B and 175B models, with a cosine decay to 10% of its value, a weight decay of 0.01 and AdamW betas of 0.9 and 0.95 (Section 3); the entry records the report's prose value. The report's own Table 1 (Appendix B) sets `optimizer.params.lr` to 9.7e-05 and `min-lr` to 9.7e-06, ten times the prose learning rate, and the training configuration of the GPT-NeoX library at https://github.com/EleutherAI/gpt-neox (commit c560814b2d0c2487940749324052720285dcaf42, `configs/20B.yml`) agrees with the table, its `lr` of 0.97e-4 and `min_lr` of 0.97e-5; the report's prose and its configuration disagree, and the entry does not know which the released weights were trained with. The same configuration enables fp16 training and sets `gpt_j_residual` to true, the parallel block the report describes.
- The report's Table 1 enables fp16 training (`fp16.enabled True`), and the released checkpoint's file records `torch_dtype: float16`, a property of the file rather than of the training run; the entry records the training precision from the report, as for Pythia.
- The report states no post-training of the released checkpoint, and the model card describes it as pre-trained and not fine-tuned for downstream tasks; `post-training`, `reasoning-mode` and `distilled-from` are therefore left empty.
- The Hugging Face repository of the weights was created on 7 April 2022, a week before the arXiv submission of 14 April 2022, and the report says the weights will be made freely available; `released` carries the day the repository was created.