---
type: definition
kind: object
family: trained-model
summary: "OpenAI's causal Transformer language model of 2019, released in four sizes up to 1.542 billion parameters and trained on the 40 GB WebText corpus."
axis: architecture
source: "[[solaiman2019release]]"
locator: "Overview"
# Release
developer: OpenAI
released: "2019-11-05"
open-weights: yes
license: "Modified MIT License"
modalities: text
config: https://huggingface.co/openai-community/gpt2-xl/raw/main/config.json
# Size
parameters: 1.542e9
active-parameters:
layers: 48
width: 1600
ffn-width:
head-dimension:
attention-heads: 25
key-value-heads:
vocabulary: 50257
context-length: 1024
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding:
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
optimizer:
schedule:
batch-size: "512 (the report does not give its unit)"
precision:
multi-token-prediction: no
data: "WebText: the text of 45 million outbound links from Reddit posts with at least 3 karma, slightly over 8 million documents and 40 GB of text, with all Wikipedia documents removed."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GPT-2** is OpenAI's unsupervised language model of 2019, released in four sizes that OpenAI names 124 million, 355 million, 774 million and 1.5 billion parameters; this entry describes the largest, GPT-2 XL, whose technical report gives 1,542 million parameters and whose configuration file gives a Transformer language model of 48 blocks of width 1,600 and 25 attention heads, a byte-level byte-pair-encoding vocabulary of 50,257 tokens and a context of 1,024 tokens. For a text $u_1, \dots, u_T$ of $T$ tokens the model assigns

$$P(u_1, \dots, u_T) = \prod_i P(u_i \mid u_1, \dots, u_{i-1}),$$

where the product runs over the $T$ positions of the text, and it was trained to maximize this probability on WebText, the text of 45 million links posted on Reddit that received at least 3 karma, slightly over 8 million documents and 40 GB of text, with all Wikipedia documents removed. The technical report's modifications to the GPT model are the [[Layer normalization (definition)|layer normalization]] at the input of each sub-block with another after the final block, the initialization of the residual path scaled by $1/\sqrt{L}$, the vocabulary of 50,257 and the context of 1,024 tokens; it reports that the largest model reaches state-of-the-art zero-shot results on 7 of the 8 language-modeling datasets it tests, and that performance improves log-linearly with model size across the tasks it measures.

> [!notation]
> - $P$ — the probability that the model assigns to a sequence of tokens.
> - $T$ — the number of tokens in a sequence.
> - $u$ — a token of a sequence, at position $i$ written $u_i$.

```quote
GPT-2 is a large-scale unsupervised language model that generates coherent paragraphs of text, first announced by OpenAI in February 2019 [65]. We developed four variants of the model, ranging in size from small (124 million parameters) to large (~1.5 billion parameters). We chose a staged release process, releasing the smallest model in February, but withholding larger models due to concerns about the potential for misuse, such as generating fake news content, impersonating others in email, or automating abusive social media content production [56]. We released the 355 million parameter model in May as part of a staged release process. We released our 774 million parameter model in August with a six-month follow up announcement, and we are now releasing our 1.5 billion parameter model.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, [openai-community/gpt2-xl](https://huggingface.co/openai-community/gpt2-xl): 48 layers, a width of 1,600, 25 attention heads, 50,257 tokens, 1,024 positions and the activation `gelu_new`, which names the [[GELU]]. It agrees with Table 2 of the technical report on the depth and the width.
- The technical report is [[Language Models are Unsupervised Multitask Learners]] (Radford et al., 2019). It states the objective (Section 2, Eq. 1), WebText (Section 2.1), the modifications to the GPT model (Section 2.3) and the sizes (Section 2.3, Table 2), and it reports the zero-shot results (Abstract and Section 3).
- The release of the 1.5-billion-parameter model on 5 November 2019 together with its code and weights is from OpenAI's announcement [[GPT-2: 1.5B release]], and the licence and the description of the released weights are from [[GPT-2 XL model card]].
- The report gives no head dimension and the configuration gives none; the configuration's width of 1,600 over 25 heads gives 64. The report and the configuration give no feed-forward width. Both properties are left empty rather than filled with a number that no source states.
- The model uses [[Multi-head attention]], so each of the 25 heads has its own keys and values; no source states a number of key and value heads, and the property is left empty.
- Neither the report nor the configuration states how positions are encoded, whether the input and output embeddings are tied, or the number format of training. The configuration gives 1,024 positions but not their form. These properties are left empty.
- The report names no optimizer and no learning-rate schedule and gives no number of training tokens; it says that the learning rate of each model was tuned by hand, and it gives the batch size as 512 without its unit.
- The report's Table 2 gives 1542M parameters for the largest model; the abstract, the release announcement and the model card round it to 1.5 billion.
- No source cited here describes routed experts, so `experts` and the properties beside it are left empty, and `active-parameters` is left empty rather than repeat `parameters`.
- The model is pretrained only: no source cited here describes post-training, a reasoning mode or a model it was distilled from, and those properties are left empty.
- The report writes `N` for the number of residual layers, which this note writes $L$: the depth, the number of blocks.
