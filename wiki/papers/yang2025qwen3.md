---
type: paper
title: "Qwen3 Technical Report"
authors: [An Yang, Anfeng Li, Baosong Yang, Beichen Zhang, Binyuan Hui, Bo Zheng, Bowen Yu, Chang Gao, Chengen Huang, Chenxu Lv, Chujie Zheng, Dayiheng Liu, Fan Zhou, Fei Huang, Feng Hu, Hao Ge, Haoran Wei, Huan Lin, Jialong Tang, Jian Yang, Jianhong Tu, Jianwei Zhang, Jianxin Yang, Jiaxi Yang, Jing Zhou, Jingren Zhou, Junyang Lin, Kai Dang, Keqin Bao, Kexin Yang, Le Yu, Lianghao Deng, Mei Li, Mingfeng Xue, Mingze Li, Pei Zhang, Peng Wang, Qin Zhu, Rui Men, Ruize Gao, Shixuan Liu, Shuang Luo, Tianhao Li, Tianyi Tang, Wenbiao Yin, Xingzhang Ren, Xinyu Wang, Xinyu Zhang, Xuancheng Ren, Yang Fan, Yang Su, Yichang Zhang, Yinger Zhang, Yu Wan, Yuqiong Liu, Zekun Wang, Zeyu Cui, Zhenru Zhang, Zhipeng Zhou, Zihan Qiu]
year: 2025
venue: "arXiv preprint"
arxiv: "2505.09388"
summary: Introduces the Qwen3 series of dense and mixture-of-experts language models, including the flagship Qwen3-235B-A22B, pretrained on 36 trillion tokens and post-trained for switchable thinking and non-thinking modes.
review: draft
---

## What it shows

- The Qwen3 series has six dense models and two mixture-of-experts models, from 0.6 to 235 billion parameters; the flagship Qwen3-235B-A22B has 235B parameters in all and 22B activated for each token, 94 layers, 64 query heads and 4 key and value heads, 128 experts of which 8 act on a token, no shared experts, and a context length of 128K (Section 2 and Table 2).
- The dense and mixture-of-experts models share one architecture: grouped-query attention, SwiGLU, rotary position embeddings, RMSNorm with pre-normalization, no QKV bias and QK-norm; the mixture-of-experts models use fine-grained expert segmentation and a global-batch load-balancing loss (Section 2).
- The models are pretrained on 36 trillion tokens of 119 languages and dialects in three stages: over 30 trillion tokens at a sequence length of 4,096, about 5 trillion more of higher-quality data with a larger proportion of STEM, coding, reasoning and synthetic data, and hundreds of billions at 32,768 with the RoPE base frequency raised from 10,000 to 1,000,000, with YaRN and Dual Chunk Attention giving a four-fold increase of the sequence length at inference (Sections 3.1 and 3.2).
- Post-training has four stages: long chain-of-thought cold-start supervised fine-tuning, reinforcement learning with GRPO on 3,995 query-verifier pairs, a supervised fine-tuning stage that fuses thinking and non-thinking modes with `/think` and `/no_think` flags, and general reinforcement learning over more than 20 tasks; smaller models are trained by strong-to-weak distillation from Qwen3-32B or Qwen3-235B-A22B (Sections 4.1 to 4.5).
- The report gives the evaluation of the base models on general, mathematical, coding and multilingual benchmarks and of the post-trained models on general, alignment, mathematical, coding, agent and multilingual benchmarks, and reports that Qwen3-235B-A22B reaches 85.7 on AIME'24, 81.5 on AIME'25, 70.7 on LiveCodeBench v5, a Codeforces rating of 2,056 and 70.8 on BFCL v3 (Abstract, Sections 3.3 and 4.6).

## Limits

- The report is a technical description of trained models: it states no theorem and gives no guarantee, and every comparison with another model is the report's own evaluation rather than an independent benchmark.
- The report gives no optimizer, no name for the learning-rate schedule, no number for the batch size and no training precision, so those properties of the models are left empty in the catalogue.
- The report gives the vocabulary as 151,669 tokens, while the released configuration pads the embedding to 151,936; the report gives a context length of 128K in Table 2, while the released configuration sets the longest position to 40,960 and the model card ([[qwen2025modelcard]]) gives 32,768 natively and 131,072 with YaRN.
- The parameter counts are rounded in the report; the exact number of weights is the one in the safetensors record of the released checkpoint.
