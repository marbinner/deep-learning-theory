---
type: paper
title: "DeepSeek-Coder-V2: Breaking the Barrier of Closed-Source Models in Code Intelligence"
authors: ["DeepSeek-AI", "Qihao Zhu", "Daya Guo", "Zhihong Shao", "Dejian Yang", "Peiyi Wang", "Runxin Xu", "Y. Wu", "Yukun Li", "Huazuo Gao", "Shirong Ma", "Wangding Zeng", "Xiao Bi", "Zihui Gu", "Hanwei Xu", "Damai Dai", "Kai Dong", "Liyue Zhang", "Yishi Piao", "Zhibin Gou", "Zhenda Xie", "Zhewen Hao", "Bingxuan Wang", "Junxiao Song", "Deli Chen", "Xin Xie", "Kang Guan", "Yuxiang You", "Aixin Liu", "Qiushi Du", "Wenjun Gao", "Xuan Lu", "Qinyu Chen", "Yaohui Wang", "Chengqi Deng", "Jiashi Li", "Chenggang Zhao", "Chong Ruan", "Fuli Luo", "Wenfeng Liang"]
year: 2024
venue: "arXiv preprint"
arxiv: "2406.11931"
summary: "The report of DeepSeek-Coder-V2, a 236B-parameter mixture-of-experts code model continued-pretrained from DeepSeek-V2 on 6 trillion additional tokens and extended to a 128K context."
review: draft
---

## What it shows

- Presents DeepSeek-Coder-V2, an open-weight mixture-of-experts code language model with 236B total parameters and 21B activated for each token, and a 16B variant with 2.4B active parameters, both based on the DeepSeekMoE framework (Abstract, Section 1.1, Table 2).
- The 236B model is further pretrained from an intermediate checkpoint of DeepSeek-V2, which had seen 4.2 trillion tokens, on an additional 6 trillion tokens of a corpus that is 60% source code, 10% mathematics and 30% natural language, for 10.2 trillion tokens in all (Abstract, Section 1, Section 2, Section 3.3).
- States that the architecture follows DeepSeek-V2, and that the 16B and 236B hyperparameter settings correspond to those of DeepSeek-V2-Lite and DeepSeek-V2 respectively (Section 3.2).
- Extends the context from 16K to 128K tokens with YaRN, at a scale of 40, and continues training in two stages, one at 32K and one at 128K (Abstract, Section 3.4).
- Trains with AdamW at a weight decay of 0.1, a cosine learning-rate decay after 2,000 warmup steps to 10% of the initial rate, and a 0.5 fill-in-the-middle rate for the 16B model, whose 236B sibling is trained on next-token prediction alone (Section 3.1, Section 3.3, Table 2).
- Aligns the chat models by supervised fine-tuning on a 300M-token instruction set and reinforcement learning with Group Relative Policy Optimization, with a reward model trained on compiler feedback for code (Section 3.5).
- Reports scores of 90.2% on HumanEval and 76.2% on MBPP with the EvalPlus pipeline, 43.4% on LiveCodeBench, and 75.7% on MATH (Section 1.2, Section 4).

## Limits

- The report gives architectural details only by reference to DeepSeek-V2; the numbers of the released weights are read from the published configuration file.
- It does not state the pretraining batch size, the training precision, or the placement of the normalization layers.
- It does not say what the "exponential normalization technique" that it reverted from is, beyond attributing training instability to it (Section 3.2).
