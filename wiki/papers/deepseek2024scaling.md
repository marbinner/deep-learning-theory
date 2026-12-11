---
type: paper
title: "DeepSeek LLM: Scaling Open-Source Language Models with Longtermism"
authors: ["DeepSeek-AI", ":", "Xiao Bi", "Deli Chen", "Guanting Chen", "Shanhuang Chen", "Damai Dai", "Chengqi Deng", "Honghui Ding", "Kai Dong", "Qiushi Du", "Zhe Fu", "Huazuo Gao", "Kaige Gao", "Wenjun Gao", "Ruiqi Ge", "Kang Guan", "Daya Guo", "Jianzhong Guo", "Guangbo Hao", "Zhewen Hao", "Ying He", "Wenjie Hu", "Panpan Huang", "Erhang Li", "Guowei Li", "Jiashi Li", "Yao Li", "Y. K. Li", "Wenfeng Liang", "Fangyun Lin", "A. X. Liu", "Bo Liu", "Wen Liu", "Xiaodong Liu", "Xin Liu", "Yiyuan Liu", "Haoyu Lu", "Shanghao Lu", "Fuli Luo", "Shirong Ma", "Xiaotao Nie", "Tian Pei", "Yishi Piao", "Junjie Qiu", "Hui Qu", "Tongzheng Ren", "Zehui Ren", "Chong Ruan", "Zhangli Sha", "Zhihong Shao", "Junxiao Song", "Xuecheng Su", "Jingxiang Sun", "Yaofeng Sun", "Minghui Tang", "Bingxuan Wang", "Peiyi Wang", "Shiyu Wang", "Yaohui Wang", "Yongji Wang", "Tong Wu", "Y. Wu", "Xin Xie", "Zhenda Xie", "Ziwei Xie", "Yiliang Xiong", "Hanwei Xu", "R. X. Xu", "Yanhong Xu", "Dejian Yang", "Yuxiang You", "Shuiping Yu", "Xingkai Yu", "B. Zhang", "Haowei Zhang", "Lecong Zhang", "Liyue Zhang", "Mingchuan Zhang", "Minghua Zhang", "Wentao Zhang", "Yichao Zhang", "Chenggang Zhao", "Yao Zhao", "Shangyan Zhou", "Shunfeng Zhou", "Qihao Zhu", "Yuheng Zou"]
year: 2024
venue: "arXiv preprint, arXiv:2401.02954"
arxiv: "2401.02954"
summary: "The technical report of DeepSeek LLM, a dense 7B and 67B language model family trained from scratch on 2 trillion tokens, with its scaling laws for batch size, learning rate, model size and data."
review: draft
---

## What it shows

- Presents DeepSeek LLM, a family of decoder-only Transformer language models in the 7B and 67B configurations, trained from scratch on a dataset of 2 trillion tokens primarily in Chinese and English (Abstract, Section 1).
- Reports the architecture of the 67B model: 95 layers, a width of 8192, 64 attention heads and 8 key-value heads, a context length of 4096, pre-norm RMSNorm, SwiGLU feed-forward blocks and rotary positional embeddings, with Grouped-Query Attention in place of multi-head attention to reduce the inference cost (Section 2.2, Table 2).
- Reports that the 67B model's parameters were expanded in depth rather than in the intermediate width of the feed-forward layers, unlike most models that use Grouped-Query Attention (Section 2.2).
- Reports the pre-training hyperparameters: initialization with standard deviation 0.006, AdamW with `beta_1 = 0.9`, `beta_2 = 0.95` and weight decay 0.1, gradient clipping of 1.0, and a multi-step learning-rate schedule that warms up over 2000 steps and then falls to 31.6% and 10% of its maximum at 80% and 90% of the training tokens (Section 2.3).
- Fits power laws for the optimal batch size and learning rate against the compute budget, and for the optimal model scale and data scale, and reports that the optimal allocation depends on the quality of the training data (Sections 3.1 to 3.3).
- Reports the post-training pipeline: supervised fine-tuning on about 1.5 million instruction instances, followed by direct preference optimization on helpfulness and harmlessness preference data (Section 4).

## Limits

- The report is a technical report of released models, not a theory paper: it states configurations, fits scaling laws to its own runs and reports benchmark scores, and proves no theorem.
- The scaling laws are fitted to the developers' in-house datasets and to OpenWebText2, and the report itself observes that the fitted exponents change with the data distribution (Section 3.3, Table 4).
- The architectural numbers of the released weights are read from the configuration file of the checkpoint, which the report does not reproduce in full: the report gives the feed-forward intermediate dimension as `8/3 d_model`, while the configuration gives 22016.
