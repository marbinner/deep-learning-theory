---
type: definition
kind: object
family: trained-model
summary: "Meta AI's 175-billion-parameter decoder-only Transformer language model of May 2022, trained for 300 billion tokens and made available to researchers on request."
axis: architecture
source: "[[zhang2022opt]]"
locator: "Section 2.1, Table 1; Section 2.2; Appendix D"
# Release
developer: Meta AI
released: "2022-05-03"
open-weights: yes
license: "OPT-175B License Agreement (non-commercial research)"
modalities: text
config: https://huggingface.co/facebook/opt-175b/raw/main/config.json
# Size
parameters: 1.75e11
active-parameters:
layers: 96
width: 12288
ffn-width: 49152
head-dimension: 128
attention-heads: 96
key-value-heads: 96
vocabulary: 50272
context-length: 2048
tied-embeddings: true
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
qk-norm:
# Feed-forward
activation: "[[ReLU]]"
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
training-tokens: 3e11
optimizer: "[[AdamW]]"
schedule: "[[Linear decay]]"
batch-size: "2M tokens"
precision: [fp16, fp32]
multi-token-prediction: false
data: "The RoBERTa corpora (BookCorpus, Stories and CCNews v2), a subset of the Pile (CommonCrawl, DM Mathematics, Project Gutenberg, HackerNews, OpenSubtitles, OpenWebText2, USPTO and Wikipedia) and Pushshift.io Reddit, deduplicated with MinHashLSH and tokenized with GPT-2 byte-level BPE: about 180B tokens, 800 GB."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**OPT-175B** is the largest of the models in Meta AI's OPT suite, a replication of the GPT-3 class of models with 175 billion parameters in 96 blocks of width 12,288 ([[zhang2022opt]], Section 2.1 and Table 1). Each block holds [[Multi-head attention]] with 96 heads of dimension 128 and a feed-forward block of width 49,152, under pre-normalization with [[Layer normalization (definition)|layer normalization]], [[ReLU]] activations, [[Learned absolute position embeddings|learned absolute position embeddings]] and [[Residual connection|residual connections]], with a 50,272-token GPT-2 byte-level BPE vocabulary, a 2,048-token context and tied input and output embeddings; these details are those of the configuration published for the 175B model, which agrees with Table 1 of the report on the depth, width and head count. It was pretrained for 300 billion tokens, over a corpus of about 180 billion tokens drawn from the RoBERTa datasets, a subset of the Pile and Pushshift.io Reddit, with [[AdamW]], a linear warmup over the first 2,000 steps and a [[Linear decay|linear decay]] to 10% of the maximum learning rate over 300 billion tokens, a batch size of 2 million tokens, the weights in FP16 and the Adam state in FP32 (Sections 2.1–2.4; Meta's training log records the completed run on 300 billion tokens). The report describes OPT-175B as comparable to GPT-3 at about one seventh of the carbon footprint to develop; the weights are gated, and Meta provides full research access on request under a non-commercial licence (Section 1 and Appendix D).

```quote
Person or organization developing model: OPT-175B was developed by Meta AI. [...] Model date: OPT-175B was released on May 3, 2022. [...] Model type: OPT-175B is a large decoder-only transformer language model.
```

## Remarks

- The repository `facebook/opt-175b` is gated: the configuration file at the address in `config` is readable only by a reader who has been granted access. The numbers above were read from the same 175B configuration in the ungated copy `intlsy/opt-175b-hyperparam` and from Meta's released training code (`metaseq/launcher/opt_job_constants.py`); they agree with Table 1 of the report on the 96 layers, the width of 12,288 and the 96 heads, and give the feed-forward width of 49,152, the head dimension of 128, the vocabulary of 50,272 and the context of 2,048.
- The report gives 175 billion parameters and no exact count, and the configuration gives the dimensions but no total, so `parameters` carries the report's number. `active-parameters` is left empty because the model is dense: every parameter acts on every token.
- The report names only the number of layers, the number of heads and the embedding size in Table 1. The feed-forward width and the head dimension are not in the report; they are read from the configuration and Meta's training code, where the feed-forward width is four times the width and the head dimension is 128.
- The configuration sets `do_layer_norm_before` to true, so `norm-placement` is `pre`. It sets `activation_function` to `relu`, which agrees with the report's statement that all models are trained with ReLU activation (Section 2.2). The OPT implementation uses learned absolute position embeddings and a residual connection around each sub-block; the report does not describe either separately.
- The configuration gives one attention head count and no key-value head count, so every query head has its own key and value head and `key-value-heads` is 96. The HF OPT configuration ties the input and output embeddings by default, and Meta's training code passes `--share-decoder-input-output-embed`, so `tied-embeddings` is true.
- The report says that the tokenizer is the GPT-2 byte-level BPE tokenizer (Section 2.3) and does not give its size; the configuration gives 50,272 tokens. The report gives a sequence length of 2,048 (Section 2.2), which the configuration's `max_position_embeddings` confirms.
- The report gives a corpus of about 180 billion tokens (Section 2.3 and Appendix C) and a schedule that decays over 300 billion tokens (Section 2.2). Meta's training log records that the 175B run completed on 300 billion tokens, so `training-tokens` is 3e11; the run therefore passes over the 180-billion-token corpus more than once. The training log is at https://github.com/facebookresearch/metaseq/blob/main/projects/OPT/chronicles/final_update.md.
- The report gives a linear learning-rate schedule with a warmup over the first 2,000 steps in OPT-175B and a decay to 10% of the maximum rate over 300 billion tokens (Section 2.2). The entry links [[Linear decay]], the planned entry of the family for a linear schedule, although OPT stops at 10% of the maximum rather than at zero.
- The weights were kept in FP16 and the Adam state in FP32, with dynamic loss scaling (Section 2.4), so `precision` lists both. The report gives a batch size of 2 million tokens for the 175B model in Table 1.
- The model card in Appendix D gives the release date of May 3, 2022 and a non-commercial licence. Section 1 says that all models from 125M to 66B were released and that full research access to OPT-175B is provided on request. The weights are gated, and a researcher granted access can download them, so `open-weights` is yes, as for the gated [[Gemma 7B]]; the download requires a request.
- The report names ReLU as the activation (Section 2.2) but does not describe the normalization, the positional encoding or the connection; those are read from the configuration and the training code, and `qk-norm` is left empty because neither states that queries and keys are normalized.
- OPT-175B is pretrained only: the report describes no supervised fine-tuning or reinforcement learning from human feedback, so `post-training`, `reasoning-mode` and `distilled-from` are left empty. It is a dense model with no mixture of experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
