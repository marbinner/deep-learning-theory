---
type: paper
title: "2 OLMo 2 Furious"
authors: [Team OLMo, Pete Walsh, Luca Soldaini, Dirk Groeneveld, Kyle Lo, Shane Arora, Akshita Bhagia, Yuling Gu, Shengyi Huang, Matt Jordan, Nathan Lambert, Dustin Schwenk, Oyvind Tafjord, Taira Anderson, David Atkinson, Faeze Brahman, Christopher Clark, Pradeep Dasigi, Nouha Dziri, Allyson Ettinger, Michal Guerquin, David Heineman, Hamish Ivison, Pang Wei Koh, Jiacheng Liu, Saumya Malik, William Merrill, Lester James V. Miranda, Jacob Morrison, Tyler Murray, Crystal Nam, Jake Poznanski, Valentina Pyatkin, Aman Rangapur, Michael Schmitz, Sam Skjonsberg, David Wadden, Christopher Wilhelm, Michael Wilson, Luke Zettlemoyer, Ali Farhadi, Noah A. Smith, Hannaneh Hajishirzi]
year: 2024
venue: COLM 2025 (shorter version); arXiv:2501.00656
arxiv: "2501.00656"
summary: "The OLMo 2 technical report: fully open 7B, 13B and 32B language models, their architecture and stability changes, the two-stage training recipe and data mixes, and the Tülu 3 post-training recipe."
review: draft
---

## What it shows

- OLMo 2 is a family of dense autoregressive language models at 7B, 13B and 32B parameters, released with model weights, full training data, training code and recipes, training logs and thousands of intermediate checkpoints; the base models sit at the Pareto frontier of performance to training compute, often matching or outperforming open-weight models like Llama 3.1, Qwen 2.5 and Gemma 2 with fewer FLOPs (Abstract).
- The 32B model scales with [[Grouped-query attention]] — 40 query heads and 8 key-value heads — a switch from multi-head attention used in the 7B and 13B models, inspired by Qwen 3 (Section 2.3, Table 3).
- Training stability comes from: QK-norm with RMSNorm on queries and keys, z-loss regularization, no weight decay on embeddings, a lower AdamW epsilon ($10^{-8}$ instead of $10^{-5}$), initialization of all parameters from a truncated normal with standard deviation 0.02, and a reordered norm that normalizes the outputs of the attention and MLP sub-blocks before the residual addition (Section 3 summary; §3.2 initialization; §3.3.2 reordered norm and QK-norm; §3.3.3 z-loss; §3.4.1 epsilon; §3.4.2 embedding weight decay; Table 1).
- Pretraining runs in two stages: stage 1 on OLMo 2 Mix 1124 (about 3.9 trillion tokens, over 95% web data) and stage 2 (mid-training) on Dolmino Mix 1124, up-sampling high-quality and curated sources plus synthetic math data; for the 13B and 32B models the final checkpoint averages three runs on 100B tokens and one run on 300B tokens of the Dolmino mix, and the 7B model averages three runs on 50B tokens (Section 2.3).
- The 32B model is trained on 6.6 trillion tokens in all, 6.06 trillion of them in the pretraining stage (Section 2.3).
- OLMo 2-Instruct follows the Tülu 3 recipe — supervised finetuning, DPO on on-policy preference data, and RLVR — and for the 1B and 32B models RLVR is done with [[Group relative policy optimization]] (GRPO), which needs no reward model (Section 5).

## Limits

- The report does not state the training precision (no mention of bf16, fp16 or fp8 for training); the published weights are float32.
- The report gives no total parameter count for the 32B model beyond the rounded "32B" label; the exact count comes from the released safetensors files.
- The report is internally inconsistent in places: the z-loss weight is $10^{-5}$ in Table 1 but $10^{-4}$ times the square of the log of the softmax denominator in Section 3.3.3, and the caption of Table 9 says 7 trillion pretraining tokens for the 32B model while Section 2.3 says 6.06 trillion.