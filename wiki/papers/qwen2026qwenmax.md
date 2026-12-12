---
type: paper
title: "Qwen3.8-2.4T-A95B model card"
authors: [Qwen Team]
year: 2026
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/Qwen3.8-2.4T-A95B
summary: "The model card of Qwen3.8-2.4T-A95B, a text-only mixture-of-experts language model of 2.4 trillion parameters, 95 billion active on a token, with 92 layers and a 262,144-token context."
aliases: ["Qwen3.8-2.4T-A95B model card"]
review: draft
---

## What it shows

- Qwen3.8-2.4T-A95B is a causal language model released with open weights after pre-training and post-training, under the Qwen3.8-Max licence.
- The card presents it as the first Qwen-Max-class model in open release and as the base of the hosted Qwen3.8-Max, which adds vision input, non-thinking support, a 1M context and built-in tools.
- It has 2.4 trillion parameters in total and 95 billion activated on a token, a hidden dimension of 8192, a padded token embedding and LM output of 248,320, and 92 layers.
- Its hidden layout is 23 groups of three Gated DeltaNet blocks and one Gated Attention block, each followed by a mixture of experts.
- Gated DeltaNet has 128 linear attention heads for values and 16 for queries and keys, of head dimension 128. Gated Attention has 64 query heads and 4 key and value heads of dimension 256, with a rotary position embedding dimension of 64.
- Each mixture of experts has 512 experts, of which 10 routed and 1 shared expert act on a token, and an expert intermediate dimension of 2048.
- The model is trained with multi-step multi-token prediction, and its context length is 262,144 tokens natively, extensible to 1,010,000 tokens.
- It is text-only, requires thinking mode for every interaction, and does not allow thinking to be disabled; the reasoning depth is set with `reasoning_effort` at `xhigh`, `medium` or `low`.
- The card's citation block dates its blog post to August 2026; the repository of the released weights was created on 2026-08-08.

## Limits

- The card gives no pretraining token count, data mixture, optimizer, learning-rate schedule, batch size or training precision, and no method of post-training beyond the statement that a post-training stage exists.
- It does not state where normalization stands relative to each block, whether queries and keys are normalized before their product, the form of the residual connection, the routing and load-balancing rule of the mixture of experts, or the activation of the feed-forward blocks; where the released configuration states one of these, the entry of the catalogue reads it there.
- It gives the parameter counts as 2.4T and 95B without exact counts; the metadata of the released safetensors gives 2,446,182,725,504 parameters in all.
- It reports benchmark scores but no ablation that separates the contributions of the Gated DeltaNet blocks, the gated attention blocks and the mixture of experts.
- The licence is not an open-source licence: the Hub records it as a custom licence named `qwen3.8-max`, and the licence text is headed "Qwen3.8-Max License".
