---
type: definition
kind: object
family: trained-model
summary: "Meta's 120-billion-parameter scientific language model of November 2022, the largest of the Galactica family, pretrained for 450 billion tokens on a curated 106-billion-token scientific corpus and released under a non-commercial licence."
axis: architecture
source: "[[taylor2022galactica]]"
locator: "Sections 3, 4.1 and 4.2, Table 5; Section 5.1; the configuration file of the released weights"
# Release
developer: "Meta AI"
released: "2022-11"
open-weights: yes
license: "CC BY-NC 4.0 (non-commercial)"
modalities: [text]
config: https://huggingface.co/facebook/galactica-120b/raw/main/config.json
# Size
parameters: 120000000000
active-parameters:
layers: 96
width: 10240
ffn-width: 40960
head-dimension: 128
attention-heads: 80
key-value-heads: 80
vocabulary: 50000
context-length: 2048
tied-embeddings: false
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 450000000000
optimizer: "[[AdamW]]"
schedule: "[[Linear decay]]"
batch-size: "2.0M (the report does not give its unit)"
precision:
multi-token-prediction:
data: "The Galactica corpus: 106 billion tokens of open-access scientific text — 48 million papers (88B tokens), code (7B), reference material (7B), knowledge bases (2B), filtered CommonCrawl (1B), prompts (0.4B) and other sources (0.2B) — with citations wrapped in special reference tokens, step-by-step reasoning wrapped in a working-memory token, and SMILES, amino-acid and DNA sequences tokenized at the character level."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Galactica** is Meta AI's 120-billion-parameter scientific language model of November 2022, the largest of a family of decoder-only Transformer models from 125 million to 120 billion parameters trained to store, combine and reason about scientific knowledge. It is trained on a curated corpus of 106 billion tokens of open-access scientific text — 48 million papers, code, reference material, knowledge bases, filtered CommonCrawl and task prompts — for 450 billion tokens, about 4.25 epochs, with [[AdamW]] and a [[Linear decay|linear]] learning-rate decay after a longer warmup of 1.125B for this model, the unit the report does not state. Its blocks use [[Multi-head attention]] with 80 heads of dimension 128 over a width of 10,240, a feed-forward block of width 40,960 with the [[GELU]] activation, pre-normalization with [[Layer normalization (definition)|layer normalization]], [[Learned absolute position embeddings|learned absolute position embeddings]] and [[Residual connection|residual connections]], over a 50,000-token BPE vocabulary and a 2,048-token context; the numbers of the blocks are those of the configuration file of the released weights, which agrees with Table 5 of the report on the depth, the width, the head count and the head dimension. What sets the family apart from general language models is its interface to scientific data: unlike the uncurated crawl-based paradigm of existing language models, citations are wrapped in reference tokens that the model predicts from the context before them, step-by-step reasoning is wrapped in a working-memory token `<work>`, and SMILES, amino-acid and DNA sequences are tokenized at the character level inside special tokens, so that one model both answers scientific questions and interfaces with these modalities. The paper reports 68.2% on its LaTeX-equations probe against text-davinci-002's 49.0%, 41.3% on mathematics MMLU with the `<work>` token against Chinchilla's 35.7%, and citation prediction that outperforms tuned sparse and dense retrieval approaches, with the accuracy rising smoothly with scale.

```quote
In this paper we introduce Galactica: a large language model that can store, combine and reason about scientific knowledge. We train on a large scientific corpus of papers, reference material, knowledge bases and many other sources. [...] Galactica uses a Transformer architecture in a decoder-only setup (Vaswani et al., 2017), with the following modifications: [...] GeLU Activation - we use GeLU activations for all model sizes [...] Context Window - we use a 2048 length context window for all model sizes. [...] No Biases - following PaLM, we do not use biases in any of the dense kernels or layer norms [...] Learned Positional Embeddings - we use learned positional embeddings for the model. [...] Vocabulary - we construct a vocabulary of 50k tokens using BPE (Sennrich et al., 2015).
```

## Remarks

- The entry is the `huge` checkpoint of the family, `facebook/galactica-120b`; the family also released `mini` (125M), `base` (1.3B), `standard` (6.7B) and `large` (30B), which Table 5 of the report details and whose sizes the model card lists. The numbers of the architecture are those of the configuration file of the released weights: it gives `num_hidden_layers` 96, `hidden_size` 10240, `ffn_dim` 40960, `num_attention_heads` 80, `vocab_size` 50000, `max_position_embeddings` 2048, `activation_function` gelu, `do_layer_norm_before` true and `learned_embeddings` true, all of which agree with the report; the report's Table 5 gives the same depth, width, head count and head dimension. `head-dimension` is the 128 that Table 5 gives for the 120B model; the report does not state a feed-forward width, and `ffn-width` is the configuration's `ffn_dim`.
- The configuration gives one attention head count and no key-value head count, so every query head has its own key and value head and `key-value-heads` is 80, as in [[OPT-175B]]. The weight index of the released weights names `lm_head.weight` and `model.decoder.embed_tokens.weight` as separate tensors, so the released checkpoint is not the tied one and `tied-embeddings` is false. The report does not state either.
- `parameters` is the 120 billion that the report's Table 5 and the model card give for this checkpoint; no source states an exact count.
- The report says that following PaLM it uses no biases in the dense kernels or layer norms (Section 4.1); the released configuration sets `enable_bias` to true, and its weight index names a bias for every projection, every feed-forward layer and every layer norm. Where the two disagree, the configuration describes the released weights, and the report's statement is not repeated here.
- The report gives no training precision, so `precision` is left empty; the released weights are stored in float16. The report describes no multi-token prediction objective, so `multi-token-prediction` is left empty. The report gives the batch size only as 2.0M in Table 5 without a unit, and the batch size of the other sizes is given the same way; the entry does not guess the unit.
- The schedule: the report states a linear decay of the learning rate down to 10% of its value after a warmup, and Table 5 gives the warmup of the 120B model as 1.125B without a unit, as it gives the batch size without one; the entry links [[Linear decay]] for the decay. The report gives the maximum learning rate of the 120B model as $0.7\times 10^{-5}$, the gradient-norm clipping at 1.0, the dropout and attention dropout at 0.1, and [[AdamW]] with the moments decayed at 0.9 and 0.95 and weight decay 0.1 (Section 4.2); no property of the family takes these numbers, and they are recorded here.
- The `data` property is the Galactica corpus of Table 2: 106 billion tokens in total, 88 billion from 48 million papers (arXiv, PMC, Semantic Scholar, PubMed and other sources), 7 billion of code, 7 billion of reference material, 2 billion of knowledge bases, 1 billion of filtered CommonCrawl, 0.4 billion of prompts and 0.2 billion of other sources. The paper states that the corpus is open-access only (Section 7.1), and that the prompts included in pre-training number 783,599, or 358 million tokens (Table 4). The special tokens of Section 3.1 — reference tokens for citations, the `<work>` token for step-by-step reasoning, and character-level tokenization of SMILES, amino-acid and DNA sequences — are part of the interface the model is trained with.
- The report describes no post-training: it performs prompt pre-training (task prompts mixed into pre-training, Section 3.2) and states that instruction tuning was not performed (Section 7.1), so `post-training` and `reasoning-mode` are left empty. The model is dense: no expert counts are stated anywhere, and the expert properties are left empty.
- `released` is November 2022, the month of the paper's first version and of the creation of the Hugging Face repository; the model card says "November 2022". The model card gives the licence as the non-commercial CC BY-NC 4.0, and the paper says the models are open sourced (Abstract; Section 8).
- The paper reports the findings about Galactica in Sections 5.2 to 5.4 with their tables, and names no model system or architecture for them beyond the model itself; the entry above names only what the paper states. Table 11 shows GAL 30B already above the fine-tuned dense retriever on PWC and Contextual Citations (44.7% vs 27.6%, 31.5% vs 8.2%) and GAL 120B above it on all three (51.9%/69.1%/36.6% vs 27.6%/11.8%/8.2%); the paper's own sentence on scale is that "At larger scales, Galactica outperforms the retrieval-based approaches as its context-associative power improves" (Section 5.4.1), which the entry follows rather than reads as a claim about one checkpoint.
