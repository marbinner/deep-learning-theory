---
type: paper
title: "Qwen3 Technical Report"
authors: ["An Yang", "Anfeng Li", "Baosong Yang", "Beichen Zhang", "Binyuan Hui", "Bo Zheng", "Bowen Yu", "Chang Gao", "Chengen Huang", "Chenxu Lv", "Chujie Zheng", "Dayiheng Liu", "Fan Zhou", "Fei Huang", "Feng Hu", "Hao Ge", "Haoran Wei", "Huan Lin", "Jialong Tang", "Jian Yang", "Jianhong Tu", "Jianwei Zhang", "Jianxin Yang", "Jiaxi Yang", "Jing Zhou", "Jingren Zhou", "Junyang Lin", "Kai Dang", "Keqin Bao", "Kexin Yang", "Le Yu", "Lianghao Deng", "Mei Li", "Mingfeng Xue", "Mingze Li", "Pei Zhang", "Peng Wang", "Qin Zhu", "Rui Men", "Ruize Gao", "Shixuan Liu", "Shuang Luo", "Tianhao Li", "Tianyi Tang", "Wenbiao Yin", "Xingzhang Ren", "Xinyu Wang", "Xinyu Zhang", "Xuancheng Ren", "Yang Fan", "Yang Su", "Yichang Zhang", "Yinger Zhang", "Yu Wan", "Yuqiong Liu", "Zekun Wang", "Zeyu Cui", "Zhenru Zhang", "Zhipeng Zhou", "Zihan Qiu"]
year: 2025
venue: "arXiv preprint"
arxiv: "2505.09388"
summary: "The Qwen team's report on the Qwen3 series, its six dense models and two mixture-of-experts models, with their architecture, three-stage pre-training and the distillation that post-trains the smaller ones."
review: draft
---

## What it shows

- The Qwen3 series has six dense models, Qwen3-0.6B, 1.7B, 4B, 8B, 14B and 32B, and two mixture-of-experts models, Qwen3-30B-A3B and Qwen3-235B-A22B, of which the flagship has 235 billion parameters of which 22 billion are activated per token (Section 2).
- The dense models follow Qwen2.5: grouped-query attention, SwiGLU, rotary position embeddings and RMSNorm with pre-normalization; the QKV bias of Qwen2 is removed and QK-Norm is added to the attention mechanism (Section 2).
- Table 1 gives, for Qwen3-8B, 36 layers, 32 query heads over 8 key and value heads, untied input and output embeddings, and a context length of 128K; the six dense models have 28 to 64 layers and tie or untie their embeddings as the table lists.
- The models use a byte-level byte-pair-encoding tokenizer with a vocabulary of 151,669 tokens (Section 2).
- Pre-training runs in three stages on 36 trillion tokens in 119 languages and dialects: a general stage on over 30 trillion tokens at a sequence length of 4,096, a reasoning stage on about 5 trillion higher-quality tokens, and a long-context stage on hundreds of billions of tokens at a sequence length of 32,768, with the rotary base frequency raised from 10,000 to 1,000,000 by ABF and YaRN and Dual Chunk Attention added to reach four times the sequence length at inference (Sections 3.1 and 3.2).
- The learning rate and the batch size of each model come from scaling laws fitted for the three stages; the report gives no optimizer, no schedule by name and no number of tokens for one model (Section 3.2).
- The post-training of the flagship models has four stages: a long chain-of-thought cold start on supervised data (Section 4.1), reasoning reinforcement learning with GRPO on 3,995 query-verifier pairs (Section 4.2), a thinking-mode fusion stage of continual supervised fine-tuning that fuses the two modes through `/think` and `/no_think` flags in the chat template, with the model in thinking mode by default (Section 4.3), and a general-domain reinforcement learning stage with rule-based and model-based rewards (Section 4.4).
- For the lightweight models, the five dense ones of 0.6B, 1.7B, 4B, 8B and 14B and the MoE Qwen3-30B-A3B, a strong-to-weak distillation is designed to replace that pipeline: off-policy distillation on teacher outputs generated with both modes, then on-policy distillation in which the student aligns its logits with a teacher's, Qwen3-32B or Qwen3-235B-A22B, by minimising the KL divergence (Section 4.5).
- Distillation from teacher models outperforms reinforcement learning in performance and training efficiency for the smaller models (Section 1); it gives higher Pass@1 and improved Pass@64 with a tenth of the GPU hours of the four-stage pipeline (Section 4).
- From one off-policy distilled 8B checkpoint, on-policy distillation reaches better performance than reinforcement learning on math and code at about a tenth of the GPU hours, and it raises the pass@64 scores on AIME'24 and AIME'25, which reinforcement learning leaves where they were (Section 4.7).
- Qwen3-8B and Qwen3-4B are compared with DeepSeek-R1-Distill-Qwen-14B and -32B in the thinking mode and with Llama-3.1-8B-Instruct, Gemma-3-12B-IT, Qwen2.5-7B-Instruct and Qwen2.5-14B-Instruct in the non-thinking mode, and the report says these edge-side models outperform baselines with more parameters in either mode (Section 4.6).

## Limits

- The report gives Qwen3-8B 8 billion parameters in Tables 6, 17 and 18, which list it with 8 billion total and 8 billion activated parameters; the exact count of the released checkpoint, 8,190,735,360, is given by the safetensors record of the model card, not by the report. The report gives no per-model token count, no optimizer, no learning-rate schedule by name, no batch size, no training precision and no description of the residual connections.
- The 36 trillion tokens of pre-training data and the three stages are described for the series, not for one model, and the report says the learning rate and the batch size of each model were set by scaling laws without printing them.
- The four-stage post-training pipeline is described for the flagship models; the smaller models, Qwen3-8B among them, are the models the distillation pipeline is designed for, and the report names no teacher for any one of them, only the two models from which a teacher is drawn.
- The architecture of the dense models is stated in words and in Table 1, which gives no width, no feed-forward width, no head dimension, no vocabulary and no context length in tokens beyond 128K; the released configuration file gives those.
