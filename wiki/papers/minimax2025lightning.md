---
type: paper
title: "MiniMax-01: Scaling Foundation Models with Lightning Attention"
authors: ["MiniMax", "Aonian Li", "Bangwei Gong", "Bo Yang", "Boji Shan", "Chang Liu", "Cheng Zhu", "Chunhao Zhang", "Congchao Guo", "Da Chen", "Dong Li", "Enwei Jiao", "Gengxin Li", "Guojun Zhang", "Haohai Sun", "Houze Dong", "Jiadai Zhu", "Jiaqi Zhuang", "Jiayuan Song", "Jin Zhu", "Jingtao Han", "Jingyang Li", "Junbin Xie", "Junhao Xu", "Junjie Yan", "Kaishun Zhang", "Kecheng Xiao", "Kexi Kang", "Le Han", "Leyang Wang", "Lianfei Yu", "Liheng Feng", "Lin Zheng", "Linbo Chai", "Long Xing", "Meizhi Ju", "Mingyuan Chi", "Mozhi Zhang", "Peikai Huang", "Pengcheng Niu", "Pengfei Li", "Pengyu Zhao", "Qi Yang", "Qidi Xu", "Qiexiang Wang", "Qin Wang", "Qiuhui Li", "Ruitao Leng", "Shengmin Shi", "Shuqi Yu", "Sichen Li", "Songquan Zhu", "Tao Huang", "Tianrun Liang", "Weigao Sun", "Weixuan Sun", "Weiyu Cheng", "Wenkai Li", "Xiangjun Song", "Xiao Su", "Xiaodong Han", "Xinjie Zhang", "Xinzhu Hou", "Xu Min", "Xun Zou", "Xuyang Shen", "Yan Gong", "Yingjie Zhu", "Yipeng Zhou", "Yiran Zhong", "Yongyi Hu", "Yuanxiang Fan", "Yue Yu", "Yufeng Yang", "Yuhao Li", "Yunan Huang", "Yunji Li", "Yunpeng Huang", "Yunzhi Xu", "Yuxin Mao", "Zehan Li", "Zekang Li", "Zewei Tao", "Zewen Ying", "Zhaoyang Cong", "Zhen Qin", "Zhenhua Fan", "Zhihang Yu", "Zhuo Jiang", "Zijia Wu"]
year: 2025
venue: "arXiv preprint, arXiv:2501.08313"
arxiv: "2501.08313"
summary: "Introduces MiniMax-01: MiniMax-Text-01, a 456B-parameter mixture-of-experts model of which 45.9B parameters act on each token, on a hybrid of lightning and softmax attention with a one-million-token context, and MiniMax-VL-01 from it."
review: draft
---

## What it shows

- MiniMax-Text-01 has 80 layers, of which one softmax-attention block follows every 7 lightning-attention blocks; each attention module has 64 heads of dimension 128, the softmax layers use grouped-query attention with group size 8, RoPE is applied to half the head dimension, the hidden size is 6144, each layer has 32 experts with top-2 routing whose FFN has hidden dimension 9216, and the model has 456 billion total parameters of which 45.9 billion are activated per token.
- Its context window reaches 1 million tokens during training and extrapolates to 4 million tokens during inference, at an affordable cost.
- It is pretrained with AdamW and a linear-warmup-then-constant-then-lowered-then-exponential-decay learning-rate schedule, on a corpus of academic literature, books, web content and code tokenized into a 200K vocabulary, and aligned with supervised fine-tuning, offline DPO, online reinforcement learning with a modified GRPO, and a harmless reward model.
- On core academic benchmarks and on long-context benchmarks it performs comparably to top-tier closed-source models such as GPT-4o and Claude-3.5-Sonnet while offering a 20-32 times longer context window.

## Limits

- The report does not state the number of training tokens of the final model beyond the learning-rate schedule, nor the training precision.
- The report and the published configuration file of the released weights differ on the RoPE base frequency (10,000 in the report, 10,000,000 in the configuration and in the model card of the weights); this wiki takes the configuration's value, which describes the released weights.