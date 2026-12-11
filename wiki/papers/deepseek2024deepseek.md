---
type: paper
title: "DeepSeek-V2: A Strong, Economical, and Efficient Mixture-of-Experts Language Model"
authors: ["DeepSeek-AI", "Aixin Liu", "Bei Feng", "Bin Wang", "Bingxuan Wang", "Bo Liu", "Chenggang Zhao", "Chengqi Dengr", "Chong Ruan", "Damai Dai", "Daya Guo", "Dejian Yang", "Deli Chen", "Dongjie Ji", "Erhang Li", "Fangyun Lin", "Fuli Luo", "Guangbo Hao", "Guanting Chen", "Guowei Li", "H. Zhang", "Hanwei Xu", "Hao Yang", "Haowei Zhang", "Honghui Ding", "Huajian Xin", "Huazuo Gao", "Hui Li", "Hui Qu", "J. L. Cai", "Jian Liang", "Jianzhong Guo", "Jiaqi Ni", "Jiashi Li", "Jin Chen", "Jingyang Yuan", "Junjie Qiu", "Junxiao Song", "Kai Dong", "Kaige Gao", "Kang Guan", "Lean Wang", "Lecong Zhang", "Lei Xu", "Leyi Xia", "Liang Zhao", "Liyue Zhang", "Meng Li", "Miaojun Wang", "Mingchuan Zhang", "Minghua Zhang", "Minghui Tang", "Mingming Li", "Ning Tian", "Panpan Huang", "Peiyi Wang", "Peng Zhang", "Qihao Zhu", "Qinyu Chen", "Qiushi Du", "R. J. Chen", "R. L. Jin", "Ruiqi Ge", "Ruizhe Pan", "Runxin Xu", "Ruyi Chen", "S. S. Li", "Shanghao Lu", "Shangyan Zhou", "Shanhuang Chen", "Shaoqing Wu", "Shengfeng Ye", "Shirong Ma", "Shiyu Wang", "Shuang Zhou", "Shuiping Yu", "Shunfeng Zhou", "Size Zheng", "T. Wang", "Tian Pei", "Tian Yuan", "Tianyu Sun", "W. L. Xiao", "Wangding Zeng", "Wei An", "Wen Liu", "Wenfeng Liang", "Wenjun Gao", "Wentao Zhang", "X. Q. Li", "Xiangyue Jin", "Xianzu Wang", "Xiao Bi", "Xiaodong Liu", "Xiaohan Wang", "Xiaojin Shen", "Xiaokang Chen", "Xiaosha Chen", "Xiaotao Nie", "Xiaowen Sun", "Xiaoxiang Wang", "Xin Liu", "Xin Xie", "Xingkai Yu", "Xinnan Song", "Xinyi Zhou", "Xinyu Yang", "Xuan Lu", "Xuecheng Su", "Y. Wu", "Y. K. Li", "Y. X. Wei", "Y. X. Zhu", "Yanhong Xu", "Yanping Huang", "Yao Li", "Yao Zhao", "Yaofeng Sun", "Yaohui Li", "Yaohui Wang", "Yi Zheng", "Yichao Zhang", "Yiliang Xiong", "Yilong Zhao", "Ying He", "Ying Tang", "Yishi Piao", "Yixin Dong", "Yixuan Tan", "Yiyuan Liu", "Yongji Wang", "Yongqiang Guo", "Yuchen Zhu", "Yuduan Wang", "Yuheng Zou", "Yukun Zha", "Yunxian Ma", "Yuting Yan", "Yuxiang You", "Yuxuan Liu", "Z. Z. Ren", "Zehui Ren", "Zhangli Sha", "Zhe Fu", "Zhen Huang", "Zhen Zhang", "Zhenda Xie", "Zhewen Hao", "Zhihong Shao", "Zhiniu Wen", "Zhipeng Xu", "Zhongyu Zhang", "Zhuoshu Li", "Zihan Wang", "Zihui Gu", "Zilin Li", "Ziwei Xie"]
year: 2024
venue: "arXiv preprint"
arxiv: "2405.04434"
summary: Introduces DeepSeek-V2, a 236-billion-parameter mixture-of-experts language model with multi-head latent attention, and its 15.7-billion-parameter release DeepSeek-V2-Lite.
review: draft
---

## What it shows

- DeepSeek-V2 is a 236B-parameter mixture-of-experts language model with 21B parameters activated per token, and it uses Multi-head Latent Attention (MLA) and DeepSeekMoE.
- DeepSeek-V2-Lite is a smaller model with 27 layers, a hidden dimension of 2048, 16 attention heads of dimension 128, MLA with a KV compression dimension of 512 and a decoupled per-head dimension of 64, and DeepSeekMoE layers with 2 shared experts and 64 routed experts of intermediate width 1408, of which 6 act on each token.
- DeepSeek-V2-Lite has 15.7B total parameters, 2.4B active parameters per token and a context length of 32K, and is trained from scratch on 5.7T tokens of the DeepSeek-V2 corpus.
- DeepSeek-V2-Lite is trained with AdamW, a warmup-and-step-decay learning-rate schedule, a maximum learning rate of $4.2 \times 10^{-4}$ and a constant batch size of 4608 sequences.
- DeepSeek-V2 is pretrained on 8.1T tokens, then aligned with supervised fine-tuning and Group Relative Policy Optimization (GRPO); the larger model extends its context from 4K to 128K with [[YaRN]].

## Limits

- The report gives architectural details of DeepSeek-V2-Lite only in Appendix B, and some of its numbers differ from the published configuration file of the released weights, which this wiki prefers for the entry.
- The report does not state the training precision, the normalization placement or the exact total of parameters beyond one decimal place in billions.
