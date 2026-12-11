---
type: definition
kind: object
family: trained-model
summary: "The Technology Innovation Institute's 180-billion-parameter decoder-only language model of September 2023, with multigroup attention, pretrained on 3,500 billion tokens and released with open weights."
aliases: [Falcon-180B]
axis: architecture
source: "[[almazrouei2023falcon]]"
locator: "Abstract; Sections 4.3.1-4.3.5, 5.1-5.3; Table 15; Table 16; Appendix C"
# Release
developer: Technology Innovation Institute
released: "2023-09-06"
open-weights: yes
license: Falcon-180B TII License
modalities: text
config: https://huggingface.co/tiiuae/falcon-180B/raw/main/config.json
# Size
parameters: 1.8e11
active-parameters:
layers: 80
width: 14848
ffn-width:
head-dimension: 64
attention-heads: 232
key-value-heads: 8
vocabulary: 65024
context-length: 2048
tied-embeddings: true
# Attention
token-mixer: "[[Grouped-query attention]]"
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 3.5e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "2,048 (the report and the model card give no unit)"
precision: bf16
multi-token-prediction:
data: "RefinedWeb, filtered and deduplicated Common Crawl (76% English and 8% multilingual European), with curated books from Project Gutenberg (6%), conversations from Reddit, StackOverflow, HackerNews, IRC and YouTube subtitles (5%), permissively licensed GitHub code (3%) and technical sources from arXiv, PubMed, USPTO and Wikipedia (2%), in the proportions of Table 15 and with no source upsampled"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Falcon 180B** is the largest of the three causal decoder-only language models of the Technology Innovation Institute's Falcon series, with 180 billion parameters in 80 blocks of width 14,848 ([[almazrouei2023falcon]], Abstract; Table 16). Each block holds [[Grouped-query attention|multigroup attention]], the report's extension of multiquery attention in which the 232 query heads of dimension 64 share 8 key and value heads, and a feed-forward block with [[GELU]]; attention and the feed-forward block run in parallel on the same input, with a separate [[Layer normalization (definition)|layer normalization]] for each, and the linear layers carry no biases. Positions enter through [[RoPE]], the input and output embeddings are tied, and the vocabulary has 65,024 tokens for a context of 2,048 (Sections 4.3.1-4.3.4 and 5.2.1; Table 16). It was pretrained on 3,500 billion tokens, predominantly RefinedWeb web data with curated books, conversations, code and technical sources in the proportions of Table 15, with [[AdamW]] at a fixed weight decay of 0.1, an auxiliary z-loss, a [[Cosine decay|cosine decay]] of the learning rate after a ramp-up over 4 billion tokens, bfloat16 weights and no dropout, on up to 4,096 A100 40GB GPUs (Sections 5.1-5.3; Table 16). The report documents the pretraining only: the released checkpoint is a base model with no post-training, under the Falcon-180B TII licence (Section 1; Appendix C).

```quote
The largest model, Falcon-180B, has been trained on over 3.5 trillion tokens of text--the largest openly documented pretraining run. [...] Architecture. We use multigroup attention (Section 4.3.1) to improve the scalability of inference, an extension of multiquery (Shazeer,, 2019); we use rotary embeddings (Su et al.,, 2021); we do not use GLU (Shazeer,, 2020) because of the increased memory footprint, and use vanilla GeLU instead; we use parallel attention and MLP blocks (Wang and Komatsuzaki,, 2021) and remove biases from linear layers (Chowdhery et al.,, 2022). [...] This leads us to stay close to the vanilla architecture, and to use two separate layer norms; however, we note this introduces unnecessary additional complexity for downstream conversion to other popular formats. [...] Still, in the interest of not adding additional risks to the training of the Falcon series, we keep our embeddings tied.
```

## Remarks

- The numbers of the architecture are those of Table 16 of the report; the table of the [model card](https://huggingface.co/tiiuae/falcon-180B) agrees on the 80 layers, the width of 14,848, the head dimension of 64, the 65,024-token vocabulary and the 2,048-token sequence length, and the 232 query heads and the 8 key and value heads are Table 16's alone. The configuration file at the address in `config` is behind the access gate of the Hugging Face repository; the numbers of this entry are the report's and the model card's, and the report's Appendix C and the model card give the same licence.
- The report gives the label "180B" and no exact parameter count, and the model card gives the same label, so `parameters` carries 1.8e11. The metadata of the released weights on Hugging Face counts 179,522,565,120 parameters in bfloat16, which the label rounds. `active-parameters` is left empty because the model is dense: every parameter acts on every token.
- The report gives no feed-forward width, and the configuration file of the released weights has no key for it. The `FalconConfig` class of the `transformers` library sets `ffn_hidden_size` to four times the hidden size when it is not given, which would make it 59,392, but no source of this entry states that number, so `ffn-width` is left empty.
- The report calls the attention multigroup and identifies it with the grouped-query attention of Ainslie et al., proposed concurrently, with the number of key and value heads set to the tensor-parallel degree: 8 for Falcon-180B (Section 4.3.1; Table 16). The model card describes the same scheme, first as multiquery and then as "an internal variant which uses independent key and values per tensor parallel degree (so-called multigroup)". The entry links the catalogue entry of grouped-query attention, which is that scheme.
- The report gives two separate layer norms for the attention block and the MLP of Falcon-40B and Falcon-180B, and a single one for Falcon-7B (Section 5.2.1); it does not name the normalization, and the entry links the catalogue's definition of layer normalization, which is what the released implementation uses. The model card calls the decoder block "parallel attention/MLP with two layer norms". Neither the report nor the model card says whether the two norms stand before or after the attention and the MLP sub-blocks, and the configuration file has no key for the placement, so `norm-placement` is left empty.
- The report gives the linear layers no biases (Section 4.3.4), which no property of the family records, and says that the weights are tied (Section 5.2.1), which is `tied-embeddings: true`.
- The report gives a batch size of 2,048 for Falcon-180B in Table 16, and the model card gives the same number with a ramp-up over 100 billion tokens; neither gives a unit, and the entry repeats the number as stated rather than multiply it by the 2,048-token sequence length.
- Table 16 gives a learning rate of $1.25\times 10^{-4}$ for Falcon-180B with a cosine decay that divides it by ten, over a ramp-up of 4 billion tokens, while Section 5.2.2 gives $1.15\times 10^{-4}$; the model card gives 1.25e-4 with a cosine decay to 1.25e-5. No property of the family records the learning rate, and the entry follows the model card and Table 16 where it mentions the schedule.
- The report gives the batch-size ramp-up of 100 billion tokens in Table 16 under the row "LR Warm-up" and the learning-rate ramp-up of 4 billion tokens under "LR Ramp-up", while the text of Section 5.2.2 says that the ramp-up of the learning rate is over 4 billion tokens and the batch-size warm-up over 100 billion tokens. The entry reads the table that way, and `batch-size` records only the number.
- The pretraining mixture is Table 15 of the report, which gives fractions of 76%, 8%, 6%, 5%, 3% and 2% and used quantities of 2,700B, 400B, 214B, 168B, 115B and 57B tokens. The table of the model card gives different quantities (750B, 70B, 60B, 50B, 50B and 20B tokens, with fractions of 75%, 7%, 6%, 5%, 5% and 2%) that add up to 1,000 billion tokens, not the 3,500 billion of the run; the entry follows the report, which states that the mixture was designed for a 3,500 billion token dataset and used without upsampling for the three models (Section 5.1).
- The report gives no release date. The [announcement of the release](https://huggingface.co/blog/falcon-180b) is dated 6 September 2023, and the Hub's API gives 28 August 2023 as the creation date of the repository of the weights, so `released` carries the day of the announcement. The weights are gated: the repository requires accepting the licence before its files can be downloaded, and `open-weights` is yes as for the other gated releases of the catalogue.
- The report documents the pretraining and leaves downstream finetuning and alignment to future work (Section 1), and the model card calls the released checkpoint a raw pretrained model; `post-training`, `reasoning-mode` and `distilled-from` are therefore left empty for this checkpoint. The chat variant, `tiiuae/falcon-180B-chat`, is a separate release.
- The report states neither a query-key normalization nor a multi-token prediction objective, so `qk-norm` and `multi-token-prediction` are left empty rather than set to no. It describes no mixture of experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- No page of the wiki discusses this model yet, so the entry is linked from the hub [[Language models]] only.
