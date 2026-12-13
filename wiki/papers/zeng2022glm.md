---
type: paper
title: "GLM-130B: An Open Bilingual Pre-trained Model"
authors: [Aohan Zeng, Xiao Liu, Zhengxiao Du, Zihan Wang, Hanyu Lai, Ming Ding, Zhuoyi Yang, Yifan Xu, Wendi Zheng, Xiao Xia, Weng Lam Tam, Zixuan Ma, Yufei Xue, Jidong Zhai, Wenguang Chen, Peng Zhang, Yuxiao Dong, Jie Tang]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2210.02414"
summary: Introduces GLM-130B, a bilingual English and Chinese dense language model of 130 billion parameters trained on 400 billion tokens with the GLM blank-infilling objective, and reports its architecture, stability techniques and evaluations.
review: draft
---

## What it shows

- GLM-130B is a bilingual (English and Chinese) bidirectional dense language model of 130 billion parameters that uses the General Language Model (GLM) as its backbone rather than a GPT-style decoder, so that attention over the uncorrupted context is bidirectional and the pre-training objective is autoregressive blank infilling (Abstract; Section 1; Section 2.1).
- In blank infilling, spans of a text sequence are replaced by one mask token and the model recovers them autoregressively, with the visibility of the corrupted spans to one another fixed by a random permutation; the model mixes short blanks marked `[MASK]` with long blanks marked `[gMASK]` (Section 2.1).
- The architecture has 70 transformer layers of hidden size 12,288 with 96 attention heads, feed-forward blocks of size 32,768 that use a gated linear unit with GELU, rotary position embeddings, and DeepNorm post-normalization: the residual input is scaled by the square root of twice the number of layers, the feed-forward, value-projection and output-projection weights are initialized with Xavier normal scaled by the inverse square root of twice the number of layers, and the biases start at zero (Sections 2.1 and 2.3; Table 11).
- The tokenizer is built on icetk, whose vocabulary has 150,000 tokens, the first 20,000 of them image tokens; GLM-130B uses the remaining 130,000 for text and adds `[MASK]`, `[gMASK]`, `<sop>`, `<eop>` and `<eos>` (Appendix B.1).
- Pre-training uses 95% self-supervised blank infilling and 5% multi-task instruction pre-training over 74 prompted datasets — planned as drawn from [[T0]] and DeepStruct, but, by the paper's own account, the mixture that trained held T0's multi-task prompted-training and zero-shot task-transfer sections and excluded the DeepStruct datasets, a mistake fixed at around 23k steps (Section 2.2; Appendix C.1) — on 1.2T tokens of the Pile, 1.0T tokens of Chinese WudaoCorpora and 250G of crawled Chinese text.
- The model was trained for 400 billion tokens (about 200 billion each in Chinese and English) with sequence length 2,048, a global batch size that ramps from 192 to 4,224, AdamW with beta coefficients 0.9 and 0.95 and weight decay 0.1, a learning rate warmed up from 1e-7 to 8e-5 over the first 0.5% of samples and then decayed by a 10× cosine schedule, dropout 0.1 and gradient clipping at 1.0 (Section 2.3; Table 11).
- It trains in mixed precision with FP16 for the forward and backward passes and FP32 for the optimizer state and master weights, and stabilizes the run by shrinking the gradient of the embedding layer by a factor of 0.1 (Section 3).
- GLM-130B reaches 80.2% zero-shot accuracy on LAMBADA, 44.8% 5-shot accuracy on MMLU, and on BIG-bench-lite 13.31, 14.91 and 15.12 at 0, 1 and 3 shots, against 4.35, 11.34 and 13.18 for GPT-3 175B (Sections 5.1 to 5.3).
- It is quantized to INT4 weights without post-training, with negligible degradation on MMLU, LAMBADA and the Pile, which lets it run on 4 RTX 3090 (24G) or 8 RTX 2080 Ti (11G) GPUs (Sections 4 and 5; Table 2).

## Limits

- The report gives the model size as 130 billion throughout and no exact parameter count. The released configuration file on Hugging Face is gated, so the numbers of the architecture in this note are those of Table 11 of the report and the public `configs/model_glm_130b.sh` of the repository.
- The report's pre-training recipe has no supervised fine-tuning or reinforcement learning from human feedback stage; the fine-tuning it reports is a P-Tuning v2 experiment on SuperGLUE (Appendix C.13), an evaluation rather than post-training, so `post-training`, `reasoning-mode` and `distilled-from` are left empty.
- The weights are distributed through a request form and are subject to the GLM-130B License, which permits non-commercial research use only; the Apache-2.0 licence covers the repository's code (the repository's README and MODEL_LICENSE).
- The zero-shot evaluation excludes datasets with fixed labels and datasets from the multi-task instruction pre-training, by the criterion of Section 5.
- The stability techniques and the quantization scaling law are reported for this training run and this architecture, not derived.
