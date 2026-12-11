---
type: definition
kind: object
family: trained-model
summary: "MiniMax's open-weight multimodal mixture-of-experts model of June 2026, with ~428B parameters of which ~23B act on each token, MSA sparse attention, and a context of one million tokens."
axis: architecture
source: "[[lai2026minimax]]"
locator: "Abstract"
# Release
developer: MiniMax
released: "2026-06"
open-weights: true
license: minimax-community
modalities: [text, image, video]
config: https://huggingface.co/MiniMaxAI/MiniMax-M3/raw/main/config.json
# Size
parameters: 4.27e11
active-parameters: 2.3e10
layers: 60
width: 6144
ffn-width: 3072
head-dimension: 128
attention-heads: 64
key-value-heads: 4
vocabulary: 200064
context-length: 1048576
tied-embeddings: false
# Attention
layer-pattern: "3 dense, then 57 MoE"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
experts: 128
active-experts: 4
shared-experts: 1
dense-layers: 3
# Residual stream
# Pretraining
multi-token-prediction: true
# Post-training
reasoning-mode: switchable
review: draft
---

**MiniMax-M3** is a native multimodal model of MiniMax, released with open weights, with 427 billion parameters in all, of which 23 billion act on each token, and a context of one million tokens; its technical report states it as a production-grade natively multimodal model powered by MiniMax Sparse Attention (MSA). Its 60 blocks alternate as 3 dense blocks and 57 mixture-of-experts blocks of 128 routed experts of width 3072, one shared expert and 4 routed experts active per token, each routed expert a [[SwiGLU]] feed-forward network with the OAI clamped variant (`swigluoai`: `swiglu_alpha` 1.702, `swiglu_limit` 7.0). Its token mixers are MSA: a lightweight index branch scores key-value blocks and selects the top 16 blocks of 128 tokens each for each query and each of the 4 grouped-query groups (one per key-value head), and the main branch then performs exact block-sparse attention over the selected blocks; 64 query heads share head dimension 128 with [[RoPE]] on the first 64 dimensions, and queries and keys are normalized per head before their product. The residual stream is normalized with a RMSNorm variant with weights offset by one (`use_gemma_norm`). The model card describes the model as trained on a mixture of text, image and video data from the first step of pretraining, and describes three reasoning modes — enabled, adaptive and disabled.

```quote
We introduce MiniMax Sparse Attention (MSA), a blockwise sparse attention built upon Grouped Query Attention (GQA). A lightweight Index Branch scores key–value blocks and independently selects a Top-$k$ subset for each GQA group, enabling group-specific sparse retrieval while maintaining efficient block-level execution; the Main Branch then performs exact block-sparse attention over only the selected blocks. [...] A production-grade natively multimodal model powered by MSA has been publicly released at: https://huggingface.co/MiniMaxAI/MiniMax-M3.
```

## Remarks

- The report describes a 109B-parameter MoE model with 41 layers and a 3T-token budget, used to validate MSA (Sections 5.1 and 5.4); the report gives no number for the released MiniMax-M3. The architectural numbers below are those of the configuration file of the released weights, which describes the released weights, not the report's model.
- The report states 128 routed experts, one shared expert, top-4 routing, 3 dense layers, 64 query heads, 4 key-value heads, head dimension 128, RoPE dimension 64, a 200K-token vocabulary and a block size of 128 tokens with the top 16 blocks per query and group. The configuration of the released weights gives the same numbers, except that the hidden size is 6144 rather than 3072 and the depth is 60 rather than 41; the dense layers are wider, `dense_intermediate_size` being 12288.
- The model card gives the size as ~428B parameters and ~23B activated parameters. The safetensors metadata of the release counts 427,040,140,160 parameters in all, which is larger than the report's ~109B experimental model; the entry gives that count as 4.27e11, and the activated count is the card's.
- The model card describes MSA as reducing per-token compute to 1/20 of M2's at 1M context, with 9× prefill and 15× decode speedups compared with M2; the report gives the figures for its own 109B model (28.4× per-token attention compute, 14.2× prefill and 7.6× decoding speedups on H800), which the entry does not take as the released model's.
- The report does not state the release date. The Hugging Face record gives the repository's creation date of 2026-06-02 and the paper is dated 2026-06; the entry gives the month of the release.
- The configuration sets `hidden_act` to `swigluoai` with `swiglu_alpha` 1.702 and `swiglu_limit` 7.0. The `activation` property is left empty because the entry is a clamped variant of [[SwiGLU]] and no entry for it exists.
- The configuration sets `scoring_func` to sigmoid with `use_routing_bias` true, a per-expert bias added to the scores for the top-k choice. The report does not state how the released model routes, so `routing` is left empty.
- The report does not state the token budget, the optimizer, the schedule, the batch size or the precision of the released model's pre-training, nor its post-training; those properties are left empty. The `data` property is left empty for the same reason: the report states only that its experiments train on "a mixture of text and image/video data" (Section 5), which is not the released model's corpus; the model card describes the released model as undergoing "mixed-modality training from the very first step, enabling deeper semantic fusion across text, image, and video".
- The report does not state where normalization stands relative to each block, so `norm-placement` is left empty. The residual connection is the standard one, and the entry names no `connection`.
- The configuration declares `num_mtp_modules` 7 and `num_nextn_predict_layers` 1, so `multi-token-prediction` is set to true; the released weights do not include the modules, for the modelling file ignores any `mtp.` weight on load (`_keys_to_ignore_on_load_unexpected`) and the safetensors index of the release holds no `mtp` or `nextn` key. The report does not mention multi-token prediction.
- The token mixer is MiniMax Sparse Attention, which is neither written nor planned in the catalogue, so `token-mixer` is left empty.
