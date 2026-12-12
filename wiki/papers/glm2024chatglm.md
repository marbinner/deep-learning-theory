---
type: paper
title: "ChatGLM: A Family of Large Language Models from GLM-130B to GLM-4 All Tools"
authors: [Team GLM, ":", Aohan Zeng, Bin Xu, Bowen Wang, Chenhui Zhang, Da Yin, Dan Zhang, Diego Rojas, Guanyu Feng, Hanlin Zhao, Hanyu Lai, Hao Yu, Hongning Wang, Jiadai Sun, Jiajie Zhang, Jiale Cheng, Jiayi Gui, Jie Tang, Jing Zhang, Jingyu Sun, Juanzi Li, Lei Zhao, Lindong Wu, Lucen Zhong, Mingdao Liu, Minlie Huang, Peng Zhang, Qinkai Zheng, Rui Lu, Shuaiqi Duan, Shudan Zhang, Shulin Cao, Shuxun Yang, Weng Lam Tam, Wenyi Zhao, Xiao Liu, Xiao Xia, Xiaohan Zhang, Xiaotao Gu, Xin Lv, Xinghan Liu, Xinyi Liu, Xinyue Yang, Xixuan Song, Xunkai Zhang, Yifan An, Yifan Xu, Yilin Niu, Yuantao Yang, Yueyan Li, Yushi Bai, Yuxiao Dong, Zehan Qi, Zhaoyu Wang, Zhen Yang, Zhengxiao Du, Zhenyu Hou, Zihan Wang]
year: 2024
venue: "arXiv preprint"
arxiv: "2406.12793"
summary: Describes the ChatGLM and GLM-4 family, including the open-weight GLM-4-9B, its architecture of RMSNorm, SwiGLU, RoPE and grouped-query attention, and its pretraining on about ten trillion tokens.
review: draft
---

## What it shows

- Describes the GLM-4 series, which includes GLM-4, GLM-4-Air and GLM-4-9B, and states that the models are pretrained on ten trillion tokens mostly in Chinese and English, with a small corpus from 24 languages, and aligned by a multi-stage post-training process of supervised fine-tuning and learning from human feedback (Abstract).
- Gives the architecture choices of the recent GLM-4 models: every bias is removed except those of the query, key and value projections; RMSNorm and SwiGLU replace layer normalization and ReLU; RoPE is extended to a two-dimensional form for the 2D positional encoding of GLM; and multi-head attention is replaced by grouped-query attention, with the feed-forward width set to 10/3 of the hidden size to keep the model size (Section 2, Architecture).
- States that GLM-4-9B is pretrained on approximately ten trillion tokens of multilingual corpus with a context length of 8192 and post-trained with the same pipeline and data as GLM-4 (0520), and that it outperforms Llama-3-8B with less training compute (Section 1; Table 1).
- Describes the pretraining corpus as multilingual documents, mostly English and Chinese, from webpages, Wikipedia, books, code and research papers, tokenized with a byte-level BPE vocabulary merged with the tokens of `cl100k_base` into a unified vocabulary of about 150,000 tokens (Section 2, Pre-Training Data).
- Reports the alignment of GLM-4 as supervised fine-tuning followed by reinforcement learning from human feedback (Section 2, Alignment).
- Reports benchmark scores of GLM-4-9B on MMLU, GSM8K, MATH, BBH, GPQA, HumanEval and other English and Chinese benchmarks (Table 1).

## Limits

- The report is a description of trained models and reports no theorem or guarantee; its comparisons with other models are its own evaluation.
- The report gives no parameter count, layer count, width, head count, vocabulary size of the released tokenizer or optimizer and learning-rate schedule of GLM-4-9B; those are read from the configuration and the model card of the released weights.
- The report's statement that GLM-4-9B is post-trained is about the aligned model; the repository that the entry cites holds the base checkpoint.
- The model card of the released weights, [[zai2024glm49b]], gives the parameter count of the repository, the `glm-4` licence and the 8K context of the base version.
