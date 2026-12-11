---
type: paper
title: "Hunyuan-Large: An Open-Source MoE Model with 52 Billion Activated Parameters by Tencent"
authors: [Xingwu Sun, Yanfeng Chen, Yiqing Huang, Ruobing Xie, Jiaqi Zhu, Kai Zhang, Shuaipeng Li, Zhen Yang, Jonny Han, Xiaobo Shu, Jiahao Bu, Zhongzhi Chen, Xuemeng Huang, Fengzong Lian, Saiyong Yang, Jianfeng Yan, Yuyuan Zeng, Xiaoqin Ren, Chao Yu, Lulu Wu, Yue Mao, Jun Xia, Tao Yang, Suncong Zheng, Kan Wu, Dian Jiao, Jinbao Xue, Xipeng Zhang, Decheng Wu, Kai Liu, Dengpeng Wu, Guanghui Xu, Shaohua Chen, Shuang Chen, Xiao Feng, Yigeng Hong, Junqiang Zheng, Chengcheng Xu, Zongwei Li, Xiong Kuang, Jianglu Hu, Yiqi Chen, Yuchi Deng, Guiyang Li, Ao Liu, Chenchen Zhang, Shihui Hu, Zilong Zhao, Zifan Wu, Yao Ding, Weichao Wang, Han Liu, Roberts Wang, Hao Fei, Peijie Yu, Ze Zhao, Xun Cao, Hai Wang, Fusheng Xiang, Mengyuan Huang, Zhiyuan Xiong, Bin Hu, Xuebin Hou, Lei Jiang, Jianqiang Ma, Jiajia Wu, Yaping Deng, Yi Shen, Qian Wang, Weijie Liu, Jie Liu, Meng Chen, Liang Dong, Weiwen Jia, Hu Chen, Feifei Liu, Rui Yuan, Huilin Xu, Zhenxiang Yan, Tengfei Cao, Zhichao Hu, Xinhua Feng, Dong Du, Tinghao Yu, Yangyu Tao, Feng Zhang, Jianchen Zhu, Chengzhong Xu, Xirui Li, Chong Zha, Wen Ouyang, Yinben Xia, Xiang Li, Zekun He, Rongpeng Chen, Jiawei Song, Ruibin Chen, Fan Jiang, Chongqing Zhao, Bo Wang, Hao Gong, Rong Gan, Winston Hu, Zhanhui Kang, Yong Yang, Yuhong Liu, Di Wang, Jie Jiang]
year: 2024
arxiv: "2411.02265"
summary: "The technical report of Hunyuan-Large, Tencent's open-source MoE model with 389 billion total and 52 billion activated parameters: its architecture, KV cache compression and post-training."
review: draft
---

## What it shows

- Section 2.1: the pretraining data, primarily Chinese and English and including nearly 1.5T tokens of high-quality synthetic data, and a tokenizer of 128K tokens.
- Section 2.2: the architecture of Hunyuan-Large, a 64-layer mixture-of-experts transformer of hidden width 6400 with 389 billion parameters of which 52 billion are activated: 16 routed experts of which one is chosen per token, and one shared expert; grouped-query attention with 80 query heads and 8 key-value heads; cross-layer attention that shares the key and value cache of two consecutive layers; RoPE positional encoding.
- Section 2.2.2: KV cache compression, grouped-query attention with cross-layer attention; together they save nearly 95% of the KV cache of multi-head attention, without much side effect on model performance.
- Section 2.2.4: expert-specific learning rate scaling, which gives the shared and the specialized experts different learning rates in the ratio of their optimal rates.
- Section 2.3.3: long-context pre-training on sequences up to 256K tokens.
- Section 3: post-training of the instruct model with a supervised fine-tuning phase and an RLHF phase carried out as DPO. Section 4: the benchmarks the models reach.

## Limits

- The report is a technical report of an industrial model: it describes what Tencent built and measured, and gives no theory.
- The benchmarks compare the released checkpoints against other models of similar activated size; the numbers are Tencent's own evaluations.
