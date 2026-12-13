---
type: definition
kind: object
family: trained-model
summary: "BigCode's 15-billion-parameter code model of February 2024, trained on 4.1 trillion tokens of The Stack v2 with grouped-query attention and a 16,384-token context."
axis: architecture
source: "[[lozhkov2024starcoder]]"
locator: "Abstract; Section 1; Section 2; Section 4 and Table 4; Section 5.1; Section 6.1; Section 6.2; Section 6.3 and Tables 7 and 8"
# Release
developer: BigCode
released: "2024-02"
open-weights: yes
license: bigcode-openrail-m
modalities: [text, code]
config: https://huggingface.co/bigcode/starcoder2-15b/raw/main/config.json
# Size
parameters: 15957889024
active-parameters:
layers: 40
width: 6144
ffn-width: 24576
head-dimension:
attention-heads: 48
key-value-heads: 4
vocabulary: 49152
context-length: 16384
tied-embeddings: no
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: Grouped-query attention in all 40 layers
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
connection:
# Pretraining
training-tokens: 4.1e12
optimizer: "[[Adam]]"
schedule: "[[Cosine decay]]"
batch-size: "4.1M tokens"
precision: bf16
multi-token-prediction:
data: "4.1 trillion tokens from The Stack v2 and its companion sources: the full SWH code variant of all 619 programming languages, GitHub issues and pull requests, Kaggle and Jupyter notebooks, code documentation, and natural-language datasets on math, coding and reasoning, with opt-outs handled; the code took the repo-context file-level fill-in-the-middle transformation."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**StarCoder2-15B** is BigCode's 15-billion-parameter decoder-only code model, the largest of the three StarCoder2 models of the report, released with open weights under the bigcode-openrail-m licence in February 2024 and trained on 600+ programming languages of [[The Stack v2]] with opt-out requests excluded. Its 40 blocks have a hidden size of 6144 and use [[Grouped-query attention]] with 48 query heads and 4 key and value heads, a dense feed-forward block of width 24576 under the [[GELU]] activation and [[Layer normalization (definition)]]; the long-context stage of training adds [[Sliding-window attention]] with a window of 4096 over the 16,384-token context, positions enter through [[RoPE]], and the input and output embeddings are untied. It was pretrained on 4.1 trillion tokens of The Stack v2 and its companion sources with the [[Adam]] optimizer and [[Cosine decay]] of the learning rate after a 1,000-iteration linear warmup, at a batch size of 4.1M tokens in bfloat16, on 1024 H100 GPUs with the NeMo framework; the released checkpoint is the base model, not an instruction-tuned one, and the training data took fill-in-the-middle transformations, the repo-context file-level variant the report describes, on which the model was trained.

```quote
We train StarCoder2 models with 3B, 7B, and 15B parameters on 3.3 to 4.3 trillion tokens and thoroughly evaluate them on a comprehensive set of Code LLM benchmarks. [...] Our large model, StarCoder2-15B, significantly outperforms other models of comparable size. [...] In addition, it matches or outperforms CodeLlama-34B, a model more than twice its size. [...] We make the model weights available under an OpenRAIL license and ensure full transparency regarding the training data by releasing the SoftWare Heritage persistent IDentifiers (SWHIDs) of the source code data.
```

> [!notation]
> - $\varepsilon$ — the small constant that keeps the denominator of the Adam update away from zero.

## Remarks

- The `config` property holds the address of the configuration file of the released weights, `https://huggingface.co/bigcode/starcoder2-15b/raw/main/config.json`. The numbers it gives agree with Table 6 of the report on the hidden size 6144, the 48 heads, the 4 key-value heads, the 40 layers, the vocabulary of 49,152 and the RoPE positional encodings; it adds the intermediate size 24,576 that Table 6 does not give, and the `norm_type` of `layer_norm`, which the report does not name.
- The report gives the parameter count only as the approximation "15B" (Abstract, Section 1) and states no exact count; the entry records 15,957,889,024, which is the total number of stored parameters the F32 safetensors metadata of the released weights reports, the same source the [[StarCoder]] and SmolLM entries use, and not a number the paper states. The report's Table 6 estimates the training at 3.87e23 FLOPs for the 15B model.
- The `released` date is the month the weights went out: the repository of the 15B weights was created on 2024-02-20 and the weights and model card went up on 2024-02-27; the arXiv submission of the report is 2024-02-29.
- `context-length` is the 16,384 of the long-context stage: Section 6.3 says each model was further pre-trained for long context "using a 16,384 context length with a sliding window of 4,096, with FlashAttention-2", the configuration gives `max_position_embeddings` 16384 and `sliding_window` 4096, and the model card states the same. The base stage of training used a sequence length of 4,096 (Section 6.3), which Table 6 records as `seq_len` base-4k/long-16k.
- The `token-mixer` names [[Sliding-window attention]] because the configuration gives `sliding_window` 4096 and the model card describes "a sliding window attention of 4,096 tokens" as part of the model, as the code-model entries of the catalogue name their sliding-window and global mixers. The report says only that the long-context stage used a sliding window of 4,096 with FlashAttention-2 (Section 6.3), and the released configuration carries `sliding_window` 4096 over the 16,384-token context. Every layer has the same token mixer, so `layer-pattern` is filled: grouped-query attention in all 40 layers, as Section 6.1 states, with no alternation.
- The `activation` is taken from the configuration's `hidden_act` of `gelu_pytorch_tanh`, the tanh form of the [[GELU]], as the configuration of the released weights states it; the report does not name the activation.
- The `normalization` is taken from the configuration's `norm_type` of `layer_norm`, which the report does not name; the index of the released weights names an `input_layernorm` and a `post_attention_layernorm` in every layer; neither source states where a normalization stands relative to a sublayer, so `norm-placement` is left empty. The index names no normalization of queries or keys, and no source states one, so `qk-norm` is left empty. `connection` is left empty: the report does not state how the blocks are connected. The `head-dimension` is left empty: no source states it; the hidden size over the 48 query heads gives 128.
- The `optimizer` is [[Adam]] as the report names it, with $\beta_1 = 0.9$, $\beta_2 = 0.95$, $\varepsilon = 10^{-8}$ and a weight decay of $0.1$ (Section 6.3); the report does not say whether the decay is decoupled, so the entry names Adam and not AdamW, as the [[StarCoder]] and Codex entries do. The `schedule` names the cosine decay that follows the linear warmup of 1,000 iterations; the wiki has no entry for a warmup followed by a cosine decay as one schedule, as the Codex entry records. The `batch-size` is the 4.1M of Table 7 for the 15B model, its unit tokens as Table 7 states it.
- The `precision` is bf16: the model card gives the precision of the training as bfloat16 and says the training ran on 1024 H100 GPUs with the NeMo framework on PyTorch. The report does not state the precision; the `torch_dtype` of the configuration, float32, is the format in which the released weights are stored and not a property of the training.
- The `training-tokens` is the 4.1T of Table 7 for the 15B model, 4.49 epochs, which is the base-stage count; the long-context stage adds 200B tokens (Table 8), so the entry records the base-stage figure the table gives. The `data` property describes The Stack v2 and its companion sources (Section 1, Section 2): the training set has 900B+ unique tokens and is 4x the first StarCoder dataset, the 15B model is trained on the full SWH variant with all 619 programming languages, the-stack-v2-train-full, and all the extra sources of Section 2, for 913B+ unique tokens (Section 4, "Model capacity" and "Data composition per model size"), and the source code took the repo-context file-level fill-in-the-middle transformation (Section 5.1, "FIM").
- The `tied-embeddings` is no: the configuration gives `tie_word_embeddings` false and the index of the released weights names `lm_head.weight` and `model.embed_tokens.weight` as separate tensors.
- `active-parameters` is left empty: no source gives a figure for it, and the model is dense, so every parameter acts on a token; `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty because the feed-forward block is dense and no mixture-of-experts layer exists.
- The `post-training`, `reasoning-mode` and `distilled-from` properties are left empty: the model card says the model is "not an instruction model", the report describes no post-training beyond the long-context stage, and the model card's training section lists the pretraining and the fill-in-the-middle objective, and no post-training. The fill-in-the-middle objective and the long-context stage are stages of the training, not post-training by an entry of the families `rl-algorithm` or `loss`, so `post-training` names nothing and the fill-in-the-middle objective is described in the body.
- The `multi-token-prediction` is left empty: the fill-in-the-middle objective predicts a masked span of the input rather than several future tokens, as the [[Qwen2.5-Coder-32B]] entry records for the same objective.
- The RoPE base of the 15B models is 1e4 in the base stage: Section 6.3 says "RoPE $\theta$ values are different for StarCoder2-15B due to a bug in parsing the training configuration", against the 1e5 of Section 6.1, and Table 7 records 1e4; the 15B was scheduled for 1.1M iterations but was early stopped after 1M. The long-context stage raised RoPE $\theta$ to 1e5 (Table 8), and the configuration of the released weights carries `rope_theta` 100000, the long-context value. The RoPE base is not a property of the family, so no property of the entry records it.
