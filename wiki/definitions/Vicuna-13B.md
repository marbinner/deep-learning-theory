---
type: definition
kind: object
family: trained-model
summary: "LMSYS's open-weight 13-billion-parameter chat model of July 2023: Llama 2 fine-tuned by supervised instruction tuning on around 125K ShareGPT conversations, the language model that [[LLaVA-1.5 13B]] joins its vision encoder to."
axis: architecture
source: "[[zheng2023judging]]"
locator: "Appendix E; Section 1; the configuration file of the released checkpoint"
# Release
developer: "LMSYS"
released: "2023-07"
open-weights: true
license: "Llama 2 Community License Agreement"
modalities: [text]
config: https://huggingface.co/lmsys/vicuna-13b-v1.5/raw/main/config.json
# Size
parameters: 13.0e9
active-parameters:
layers: 40
width: 5120
ffn-width: 13824
head-dimension:
attention-heads: 40
key-value-heads: 40
vocabulary: 32000
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "[[Llama 2]] weights, then supervised instruction fine-tuning on around 125K conversations collected from ShareGPT, cleaned, converted from HTML back to markdown, and split into segments that fit the maximum context length; 370M tokens in 257K sequences"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Vicuna-13B** is LMSYS's open-weight chat assistant of 13 billion parameters, the 13B member of the Vicuna family, released on Hugging Face as `lmsys/vicuna-13b-v1.5` under the Llama 2 Community License Agreement: an autoregressive transformer language model that the [[Llama 2 13B]] base model becomes once it is fine-tuned by supervised instruction fine-tuning on user-shared conversations collected from ShareGPT ([model card](https://huggingface.co/lmsys/vicuna-13b-v1.5); [[zheng2023judging]], Appendix E). The entry records the released checkpoint, which is the one the FastChat [version table](https://github.com/lm-sys/FastChat/blob/main/docs/vicuna_weights_version.md) names v1.5, released on 1 August 2023 with the weights uploaded to the repository on 29 July 2023: the paper that introduces the family describes its Vicuna-13B, fine-tuned from a LLaMA-13B base on the cleaned ShareGPT conversations ([[zheng2023judging]], Section 1), and says in Appendix E that it uses more of them (125K) than the version in its earlier blog post (70K), and the v1.5 checkpoint of this entry was fine-tuned instead from Llama 2, its weights stored in float16. What the report says of the fine-tuning is that the conversations were cleaned and filtered — the HTML converted back to markdown, low-quality samples removed — that 125K remained after cleaning, that lengthy conversations were divided into segments that fit the model's maximum context length, and that the 7B and 13B models were trained on the same data with the same hyperparameters, a global batch size of 128, a learning rate of $2\times 10^{-5}$, three epochs and a sequence length of 2048 on the full dataset, five epochs on the small "Selected" dataset of 3K sequences, on 8 A100 GPUs with the longest run taking about 2 days (Appendix E). The configuration of the released checkpoint gives the architecture: 40 layers of width 5,120 and a feed-forward width of 13,824, [[Multi-head attention]] with 40 query heads and 40 key and value heads, [[SwiGLU]] feed-forward blocks (`hidden_act` `silu`), [[RMSNorm]] before each sublayer and [[Residual connection]]s, [[RoPE]] rotary position embeddings, a 32,000-token vocabulary and a context of 4,096 positions, with the input and output embeddings untied; the checkpoint's tensors count 13,015,864,320 parameters. The entry's `data` names the fine-tuning data; Vicuna-13B is a fine-tuned model and not a pretrained one, so the properties of pretraining are left empty.

```quote
Vicuna is created by fine-tuning a LLaMA base model using user-shared conversations gathered from ShareGPT.com with its public APIs. [...] which results in 125K conversations after data cleaning. [...] All models (Vicuna-7B/13B) are trained with the same hyperparameters: global batch size=128, learning=2e-5, epochs=3, seq length=2048. [...] The training is done with 8x A100 GPUs.
```

## Remarks

- The entry describes the released checkpoint `lmsys/vicuna-13b-v1.5`, the repository the hub line and the LLaVA entry name. Where the report and the released weights describe different checkpoints, the note says so: the paper describes the original Vicuna-13B fine-tuned from a LLaMA-13B base ([[zheng2023judging]], Section 1), the released v1.5 checkpoint is fine-tuned from Llama 2 (model card; the FastChat [version table](https://github.com/lm-sys/FastChat/blob/main/docs/vicuna_weights_version.md), which gives the release date 1 August 2023 and 370M tokens of fine-tuning data), and the paper's own text says it fine-tunes "a LLaMA base model" (Appendix E). The body and the properties follow the checkpoint and the sources that describe it.
- `parameters` is 13.0 billion, the count of the released checkpoint: 13,015,864,320, counted from the keys of the configuration and of the checkpoint's index, which the entry has counted; the sibling entry [[LLaVA-1.5 13B]] counts the same language model at the same figure. The report gives the size only as the label 13B.
- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`: `num_hidden_layers` 40 (the blocks), `hidden_size` 5120 (the width), `intermediate_size` 13824 (the feed-forward width), `num_attention_heads` 40, `num_key_value_heads` 40, `vocab_size` 32000, `max_position_embeddings` 4096, `tie_word_embeddings` false, `hidden_act` `silu` (the activation inside the [[SwiGLU]] gate) and `rms_norm_eps` $10^{-5}$ (the [[RMSNorm]]). The keys are the same at every revision of the file except two, set in August 2023, days after the weights were uploaded: `pretraining_tp` from 2 to 1 on 2 August and `use_cache` from false to true on 3 August, neither of them a change of the architecture. The checkpoint stores rotary embeddings as `rotary_emb.inv_freq` in every layer, which is [[RoPE]]. `head-dimension` is left empty: the configuration has no key for it, although $5120/40 = 128$ follows from the width and the number of query heads. `qk-norm` is left empty: no source states a normalization of the queries and the keys before their product. Every layer has the same token mixer, so `layer-pattern` is empty.
- `token-mixer` is [[Multi-head attention]] with 40 query heads and 40 key and value heads, so `key-value-heads` equals `attention-heads`, and the configuration keys `input_layernorm` and `post_attention_layernorm`, one before each sublayer of every layer, record `norm-placement: pre` and [[Residual connection]]s, as the [[Llama 2 7B]] entry does for the same architecture. The model is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` too.
- `context-length` is the 4096 of the configuration. The fine-tuning ran at a sequence length of 2048 (Appendix E); the model card does not state a context, and the 16k-context variant `lmsys/vicuna-13b-v1.5-16k` of the same release sets linear RoPE scaling to a factor of 4.
- The paper's Table 15 gives the training data: 370M tokens in 257K sequences for the full dataset ("All"), with an average of 2.9 turns per conversation and an average response length of 373 tokens; its Table 9 gives the same 370M training tokens for Vicuna-13B. The `data` property names the data of this checkpoint as the model card states it: around 125K ShareGPT conversations, cleaned, converted from HTML back to markdown and split into segments that fit the maximum context length, on top of the Llama 2 weights; the FastChat version table states the same 370M tokens for v1.5.
- Vicuna-13B is a fine-tuned model and not a pretrained one, so `training-tokens`, `optimizer`, `schedule`, `batch-size` and `precision` are left empty, as the [[Alpaca 7B]] entry does for its fine-tuned model; the fine-tuning hyperparameters are in the body. `precision` is left empty for a second reason: the released weights are stored in float16, the configuration's `torch_dtype` and the storage type of the checkpoint's tensors, which is not a statement about the precision of training. The training code of the FastChat repository is built on the Alpaca code (Appendix E) and its `TrainingArguments` set the default optimizer to `adamw_torch`, but the paper names no optimizer, no learning-rate schedule and no training precision. `multi-token-prediction` is left empty: no source states the objective beyond the next-token prediction of the autoregressive model.
- `post-training` is left empty: the fine-tuning that defines the model is supervised instruction fine-tuning, and the catalogue has no entry of the families `rl-algorithm` or `loss` for supervised fine-tuning that the property can take, as the [[Alpaca 7B]] and [[LLaVA-1.5 13B]] entries record for the same reason. `reasoning-mode` is left empty: no source describes a mode in which the model reasons at length before it answers. `distilled-from` is left empty: the ShareGPT conversations were shared ChatGPT conversations ([[zheng2023judging]], Appendix E), and ChatGPT is a closed model with no entry of the catalogue, so there is no entry the property can take.
- `open-weights` is true: the full weights are released, ungated, at `lmsys/vicuna-13b-v1.5`. The licence is the Llama 2 Community License Agreement, as the model card states. `released` is the month the weights were first uploaded: the repository was created on 29 July 2023 and the weights, the configuration and the tokenizer were uploaded that day (UTC); the FastChat version table gives the release of v1.5 as 1 August 2023, without saying what that date is the date of. The 16k-context variant of the same release followed on 1 August 2023 (UTC).
- `built-from` and `variant-of` are left empty. The base the checkpoint is fine-tuned from is Llama 2 13B, which the hub [[Language models]] plans as a trained-model entry but which has no page yet, so neither property can name it; the paper's own base, LLaMA-13B, is one size of the [[LLaMA]] family entry and has no entry of its own. The body names the base in words and links the planned [[Llama 2 13B]] page.