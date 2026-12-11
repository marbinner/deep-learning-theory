---
type: paper
title: "ERNIE 4.5 Technical Report"
aliases: ["ERNIE 4.5 Technical Report"]
authors: ["ERNIE Team, Baidu"]
year: 2025
venue: "Baidu technical report"
url: https://ernie.baidu.com/blog/publication/ERNIE_Technical_Report.pdf
summary: The technical report of the ERNIE 4.5 family, with its mixture-of-experts architecture, its multimodal pre-training recipe, its post-training and its benchmark results.
review: draft
---

## What it shows

- ERNIE 4.5 is a family of ten models: mixture-of-experts models with 47B and 3B active parameters, the largest with 424B in all, and a dense 0.3B model. All are trained with PaddlePaddle and released under the Apache 2.0 licence (Section 1).
- The architecture is a Transformer with a fine-grained mixture-of-experts feed-forward block, in which text and vision tokens are routed to separate groups of experts and shared experts see both modalities. Text experts use an intermediate dimension three times that of vision experts, and visual experts are left out of the final layer (Section 2.1).
- The language model is pre-trained in two text-only stages, at a short context and then at 32k and 128k tokens with the rotary base raised from 10k to 160k and then to 500k; the vision stages and the joint multimodal stage follow for the VLMs (Section 3.3).
- The pre-training recipe of the largest language model uses the warmup-stable-decay schedule, a learning rate of 2.2e-4, a batch size of 65M tokens, weight decay 0.1 and a gradient-norm clip of 1.0, with FP8 mixed-precision training and an exponential moving average of the parameters (Table 2, Sections 3.5 and 5.3).
- The loss adds a router orthogonalization loss and a token-balanced loss to the auxiliary loss and the [[Z-loss|z-loss]], and the router orthogonalization loss is applied through a modification of Adam analogous to AdamW (Sections 3.4.1 and 3.4.2).
- The post-training of the language models is supervised fine-tuning on 2.3 million samples for about two epochs, followed by reinforcement learning in the proximal policy optimization framework with progressive RL and unified preference optimization, which integrates a direct preference optimization loss into the PPO framework (Sections 4.1.1 to 4.1.3).
- The report gives 47% model FLOPs utilization for the largest language model on 2016 NVIDIA H800 GPUs, with 8-way expert parallelism, 12-way pipeline parallelism and ZeRO-1 data parallelism (Section 5).
- ERNIE 4.5 is equipped with a Multi-Token Prediction module, which the report uses for speculative decoding at inference and reports as a 60% increase in output throughput at a comparable time per output token (Section 6.2.3).

## Limits

- The report gives no number of pre-training tokens, and no optimizer other than the modified Adam named for the router orthogonalization loss.
- The architectural details that the report does not state, such as the hidden size, the feed-forward width, the number of dense layers, the vocabulary and the untied embeddings, are read from the published configuration file of the released weights.
- The report describes the whole family, and some of its statements are about the multimodal models; the text-only models are those of Table 1 without the vision experts.
