---
type: paper
title: "The MiniMax-M2 Series: Mini Activations Unleashing Max Real-World Intelligence"
authors: ["Aili Chen", "Aonian Li", "Baichuan Zhou", "Bangwei Gong", "Binyang Jiang", "Boji Dan", "Changhao Zhang", "Changqing Yu",
  "Chao Wang", "Cheng Ma", "Cheng Zhong", "Cheng Zhu", "Chengjun Xiao", "Chengyi Yang", "Chengyu Du", "Chenyang Zhang",
  "Chi Zhang", "Chuangyi Huang", "Chunhao Zhang", "Chunhui Du", "Chunyu Zhao", "Congchao Guo", "Da Chen", "Deming Ding",
  "Dianjun Sun", "Dong Li", "Dongyu Zhang", "Enhui Yang", "Fei Yu", "Guang Zheng", "Guodong Zheng", "Guohong Li",
  "Haichao Zhu", "Haigang Zhou", "Haimo Zhang", "Han Ding", "Hao Zhang", "Haohai Sun", "Haolin Lyu", "Haonan Lu",
  "Haoyu Wang", "Huajie Shi", "Huiyang Li", "Jiacheng Chen", "Jian Zhang", "Jiaqi Zhuang", "Jiaren Cai", "Jiaxin Pan",
  "Jiayao Li", "Jiayuan Song", "Jichuan Zhang", "Jie Wang", "Jihao Gu", "Jin Zhu", "Jingwei Dong", "Jingyang Li",
  "Jingyu Zhang", "Jingze Zhuang", "Jinhao Tian", "Jinli Liu", "Jinyi Hu", "Jun Tao", "Jun Zhang", "Junbin Ruan",
  "Junhao Xu", "Junjie Yan", "Junteng Liu", "Junxian He", "Kang Xu", "Ke Ji", "Ke Yang", "Kecheng Xiao",
  "Keyu Duan", "Keyu Li", "Le Han", "Letian Ruan", "Li Yuan", "Lianfei Yu", "Liheng Feng", "Lijie Mo",
  "Lin Li", "Linge Du", "Lingye Bao", "Lingyu Yang", "Lingyuan Zhou", "Loki", "Lu Chen", "Lunbin Zeng",
  "Ming Li", "Ming Zhong", "Mingliang Tao", "Mingyuan Chi", "Mujie Lin", "Nan Hu", "Ningxin Chen", "Peiyin Zhu",
  "Peng Gao", "Pengcheng Gao", "Pengfei Li", "Penglin Li", "Pengyu Zhao", "Qibin Ren", "Qibing Ren", "Qidi Xu",
  "Qihan Ren", "Qile Li", "Qin Wang", "Quanliang Chen", "Qunhong Zeng", "Rong Tian", "Rongxin Guo", "Rui Dong",
  "Ruitao Leng", "Ruize Zhang", "Shanqi Liu", "Shaoxiang Chen", "Shaoyu Chen", "Sheng Jia", "Shun Yao", "Shuoran Zhao",
  "Shuqi Yu", "Sichen Li", "Sicheng Pan", "Songquan Zhu", "Tengfei Li", "Tian Xie", "Tiancheng Qin", "Tianle Li",
  "Tianrun Liang", "Wei Liu", "Weiqi Xu", "Weitao Li", "Weixiang Chen", "Weiyu Cheng", "Weiyu Zhang", "Wenhu Chen",
  "Wenqian Zhao", "Xiancai Chen", "Xiangjun Song", "Xiangyuan Wang", "Xianzhen Luo", "Xiao Luo", "Xiao Su", "Xiaobo Li",
  "Xiaodong Han", "Xiaojie Wu", "Xihao Song", "Xingyi Han", "Xinyu Guan", "Xuan Lu", "Xun Zou", "Xunhao Lai",
  "Xutong Li", "Xuyang Shen", "Yan Gong", "Yan Ma", "Yang Jiao", "Yang Wang", "Yang Xu", "Yangsen Wang",
  "Ye Tang", "Yicheng Chen", "Yihang Wang", "Yinran Qiu", "Yiqi Shi", "Yiting Guo", "Yiwen Huang", "Yixuan Wang",
  "Yongyi Hu", "Yu Gao", "Yu Zhang", "Yuan Li", "Yuanxiang Ying", "Yuanzhen Zhang", "Yubo Wang", "Yuchen Song",
  "Yufeng Yang", "Yuhang Meng", "Yuhang Miao", "Yuhao Li", "Yujie Liu", "Yulin Hu", "Yunan Huang", "Yunji Li",
  "Yunyi Huang", "Yusen Zhang", "Yusu Hong", "Yutao Xie", "Yutong Zhang", "Yuwen Liao", "Yuxuan Shi", "Yuze Wenren",
  "Zebin Li", "Zehan Li", "Zejian Luo", "Zeyu Jin", "Zeyuan Sun", "Zhanpeng Zhou", "Zhaochen Su", "Zhendong Li",
  "Zhengmao Zhu", "Zhengyuan Peng", "Zhenhua Fan", "Zhi Zhang", "Zhichao Xu", "Zhiheng Lv", "Zhikang Xu", "Zhitao He",
  "Zhiwei He", "Zhongyuan Li", "Zibo Gao", "Zijia Wu", "Zijian Song", "Zijian Zhou", "Zijun Sun", "Zishan Huang",
  "Ziying Chen", "Ziyue Ge"]
year: 2026
venue: "arXiv preprint, arXiv:2605.26494"
arxiv: "2605.26494"
summary: "The technical report of the MiniMax-M2 series, a family of mixture-of-experts language models built for agentic deployment, describing the flagship M2's architecture, its 29.2T-token pre-training and its agent-native post-training."
review: draft
---

## What it shows

- Presents the MiniMax-M2 series, a family of Mixture-of-Experts language models designed end-to-end for agentic deployment, and states that the flagship M2 contains 229.9B total parameters with only 9.8B activated per token (Abstract; Section 2.1).
- Describes the M2 architecture as a 62-layer decoder-only Transformer with a hidden dimension of 3,072, a vocabulary of 200,064, full multi-head attention with grouped-query attention (48 query heads and 8 key-value heads) in every layer, rotary position embeddings throughout, and a 192K maximum context length (Section 2.1).
- Describes the feed-forward layers as mixture-of-experts layers of 256 fine-grained experts with 8 activated per token, routed by sigmoid gating with learnable expert-specific bias terms that reduce reliance on auxiliary losses (Section 2.1, Section 2.2.1).
- Describes a Multi-Token Prediction module trained with one module ($K=1$) during pre-training with a loss weight annealed from 0.3 to 0.1, expanded to three modules ($K=3$) by weight copying during the decay phase, and used for speculative decoding at inference (Section 2.3).
- Reports that pre-training ran on 29.2T tokens: 19.9T in the constant phase over web documents, academic literature, books, programming code and structured question-answering content, with code, mathematics and STEM upsampled, and a 9.3T-token decay phase that extended the context window from 8K through 32K to 192K tokens (Section 3).
- Describes the post-training pipeline: supervised fine-tuning that instills interleaved thinking, then reinforcement learning with CISPO (Clipped Importance Sampling Policy Optimization, adapted from MiniMax-M1), a composite reward of process, completion-time and performance terms, reward-to-go with a trajectory-level baseline, and mixed-domain training over reasoning, coding, agent and general tasks (Sections 5, 6.1).
- Reports evaluations of M2.7 against closed-weight frontier models on agentic coding, agentic cowork and reasoning benchmarks, and a within-series progression from M2 through M2.5 to M2.7 (Section 8).

## Limits

The report is a technical report of the developer: the architecture numbers of the flagship M2 come from its Section 2.1 and its configuration file, and the report presents no ablation of the full 229.9B model; the MoE and MTP ablations (Table 1) are on 17.8B-parameter models trained on 500B tokens. It does not state the pre-training optimizer, its schedule, the batch size or the precision of pre-training. The evaluations of Section 8 compare M2.7, a later checkpoint of the series, with closed-weight baselines under the report's own scaffolds and protocols.