---
type: definition
kind: object
family: trained-model
summary: "MosaicML's 6.7-billion-parameter decoder-style language model of May 2023, with ALiBi position biases and a GELU feed-forward, pretrained on 1 trillion tokens of text and code and released with open weights under the Apache 2.0 licence."
axis: architecture
source: "[[mosaicmlintroducing]]"
locator: "MPT-7B Base; Introducing the Mosaic Pretrained Transformers (MPT); Data; Tokenizer; Training Compute; Training Stability"
# Release
developer: MosaicML
released: "2023-05-05"
open-weights: yes
license: Apache-2.0
modalities: text
config: https://huggingface.co/gl198976/mpt-7b/raw/main/config.json
# Size
parameters: 6.7e9
active-parameters:
layers: 32
width: 4096
ffn-width: 16384
head-dimension: 128
attention-heads: 32
key-value-heads:
vocabulary: 50432
context-length: 2048
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[ALiBi]]"
qk-norm: no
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
training-tokens: 1e12
optimizer: "[[Lion]]"
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A MosaicML-curated mix of ten open-source corpora — the English subset of mC4, a semantic-deduplicated C4, CommonCrawl, arXiv, Wikipedia, Books and StackExchange subsets of RedPajama, The Stack Dedup in 18 programming languages at 10% of the tokens, the Markdown component of The Stack Dedup treated as a separate natural-language subset, and the filtered Semantic Scholar ORC — tokenized with the EleutherAI GPT-NeoX-20B tokenizer."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**MPT-7B** is MosaicML's decoder-style language model of 5 May 2023, the first of the MPT series (MosaicML Pretrained Transformer) and the first entry of its MosaicML Foundation Series: a GPT-style decoder-only transformer of 6.7 billion parameters, pretrained from scratch on 1 trillion tokens of text and code and released with open weights under the Apache 2.0 licence, for commercial use as well as research. Its architecture keeps the GPT shape and changes how positions enter and how the run behaves: there are no position embeddings, and the position of a token reaches the attention through [[ALiBi]] biases alone, which the report says removes the context length limit and makes training more resilient to loss spikes, and the attention is computed with [[FlashAttention]]. Its 32 blocks have a width of 4096 and 32 heads of dimension 128; each block normalizes its input with [[Layer normalization (definition)|layer normalization]], computed in low precision, attends over the whole context, adds the result to the residual stream, and passes it through a feed-forward block of width 16,384 with the [[GELU]] activation, again on the residual stream. The model is trained with the [[Lion]] optimizer rather than AdamW, on a MosaicML-curated mix of ten open-source corpora — text and code, with The Stack Dedup in 18 programming languages at 10% of the tokens — tokenized with the EleutherAI GPT-NeoX-20B tokenizer, whose 50,257-token vocabulary the model enlarges to 50,432, a multiple of 128 with tokens left for later UL2 training; the input and output embeddings are tied over that vocabulary. Training took about 9.5 days on 440 A100-40GB GPUs at a cost of about $200k, with PyTorch FSDP and no tensor or pipeline parallelism, and survived four hardware failures that the platform detected and resumed from automatically, with no loss spikes and no human intervention. The configuration of the released weights sets the base model's context to 2,048 tokens, which the report does not state; the finetuned MPT-7B-StoryWriter-65k+ reads 65k-token inputs and, thanks to ALiBi, generates beyond them, up to 84k tokens in the report's tests.

```quote
Introducing MPT-7B, the first entry in our MosaicML Foundation Series. MPT-7B is a transformer trained from scratch on 1T tokens of text and code. [...] [MPT-7B Base] is a decoder-style transformer with 6.7B parameters. It was trained on 1T tokens of text and code that was curated by MosaicML's data team. [...] MPT models are GPT-style decoder-only transformers with several improvements: performance-optimized layer implementations, architecture changes that provide greater training stability, and the elimination of context length limits by replacing positional embeddings with ALiBi.
```

## Remarks

- The technical report of the model is MosaicML's [Introducing MPT-7B: A New Standard for Open-Source, Commercially Usable LLMs](https://www.mosaicml.com/blog/mpt-7b), of 5 May 2023, written when MosaicML was an independent company; the Databricks blog now carries it at the same address, and the page's metadata gives the publication date of 5 May 2023. It is not on arXiv, so it is cited by its address and its paper note carries that address as `url`.
- The Hugging Face repository of the released weights, `mosaicml/mpt-7b`, no longer resolves: it asks for credentials, as do its raw files, and the MosaicML organization on the hub now lists only its MosaicBERT models, so the official repository was removed or gated after the Databricks acquisition. This is a note written from the state of the hub, not a statement of the report, which links to the repository as its download location. The numbers of the architecture were therefore read from a public copy of the configuration file of the released weights, [the one at the address in `config`](https://huggingface.co/gl198976/mpt-7b/raw/main/config.json), a mirror whose model card is a copy of the original and which serves the repository's own code alongside the weights. The report and that configuration share the model vocabulary of 50,432, the tokenizer, ALiBi as the positional encoding and a low-precision layernorm; the layer count, the widths, the head count and head dimension, the attention type, qk-norm, the bias and the context length come from the configuration and the code the mirror serves, not from the report. Where the configuration and the report disagree, the entry follows the configuration and says so.
- The numeric architecture is read from the configuration file of the released weights; the report gives the 6.7 billion parameters and the model vocabulary, and names ALiBi as the positional encoding and a low-precision layernorm, but carries none of the configuration's numbers. The configuration gives `n_layers` 32, `d_model` 4096, `n_heads` 32, `expansion_ratio` 4, `max_seq_len` 2048, `vocab_size` 50432, `attn_config.attn_type` `multihead_attention`, `attn_config.alibi` true, `attn_config.qk_ln` false, `no_bias` true, `norm_type` `low_precision_layernorm` and `tokenizer_name` EleutherAI/gpt-neox-20b. The feed-forward width of 16,384 is the ratio 4 times the width of 4,096, and the head dimension of 128 the width divided by the 32 heads; the report gives none of these.
- The `parameters` property is the report's 6.7 billion; the report gives no more precise count, and the configuration of the released weights does not count parameters. `active-parameters` is left empty because the model is dense: every parameter acts on every token.
- The `vocabulary` property is the model's 50,432, the `vocab_size` of the configuration and the size the Tokenizer section of the report gives: the tokenizer has 50,257 tokens and the model was built with 175 unused entries more, a multiple of 128 with tokens left for later UL2 training. The embedding matrix is 50,432 by 4,096, and the output layer ties to it, as the configuration and the code of the released weights both state; `tied-embeddings` is yes.
- The feed-forward blocks are not gated. The code the repository serves builds each block as `x + attn(LN_1(x))` and then `x + ffn(LN_2(x))`, each layer normalization reading the input of its sub-block, so `norm-placement` is pre; the activation of the feed-forward block is `nn.GELU(approximate='none')`, which is the [[GELU]] of the catalogue; the attention carries no biases (`no_bias` true), which is the standard multi-head attention of the catalogue. The `qk-norm` property is no because `attn_config.qk_ln` is false, and the key-value heads are the query heads: the attention is plain multi-head, with one key and value head per query head, and `key-value-heads` is left empty rather than filled with 32, as the entry reads the property as asking for the grouped case.
- The report names [[Lion]] as the optimizer of the MPT models, in place of AdamW, and says nothing of the learning-rate schedule, the batch size or the precision of training, so `schedule`, `batch-size` and `precision` are left empty. The configuration's `torch_dtype` `bfloat16` is the storage format of the mirror's copy of the weights, not a statement about training, and the entry does not read it as `precision`.
- The report describes the pretraining objective as next-token prediction, by the finetuning sections' "like pretraining", and by the model being a causal language model; it names no multi-token prediction, so `multi-token-prediction` is left empty. The entry is the base model: the report's finetuned variants — MPT-7B-StoryWriter-65k+, MPT-7B-Instruct and MPT-7B-Chat — are releases of their own, so `post-training`, `reasoning-mode` and `distilled-from` are left empty.
- The quote is assembled from three passages of the report — the opening, the MPT-7B Base section and the MPT introduction — with `[...]` for what is left out; the report's own bold and links are not kept, and its escape of the decimal point in "9.5" is not in the quote. `dlt verify` reads the page of the note's `url` and compares the quote with it.