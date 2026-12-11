---
type: paper
title: "Kimi K2: Open Agentic Intelligence"
authors: [Kimi Team, Yifan Bai, Yiping Bao, Y. Charles, Cheng Chen, Guanduo Chen, Haiting Chen, Huarong Chen, Jiahao Chen, Ningxin Chen, Ruijue Chen, Yanru Chen, Yuankun Chen, Yutian Chen, Zhuofu Chen, Jialei Cui, Hao Ding, Mengnan Dong, Angang Du, Chenzhuang Du, Dikang Du, Yulun Du, Yu Fan, Yichen Feng, Kelin Fu, Bofei Gao, Chenxiao Gao, Hongcheng Gao, Peizhong Gao, Tong Gao, Yuyao Ge, Shangyi Geng, Qizheng Gu, Xinran Gu, Longyu Guan, Haiqing Guo, Jianhang Guo, Xiaoru Hao, Tianhong He, Weiran He, Wenyang He, Yunjia He, Chao Hong, Hao Hu, Yangyang Hu, Zhenxing Hu, Weixiao Huang, Zhiqi Huang, Zihao Huang, Tao Jiang, Zhejun Jiang, Xinyi Jin, Yongsheng Kang, Guokun Lai, Cheng Li, Fang Li, Haoyang Li, Ming Li, Wentao Li, Yang Li, Yanhao Li, Yiwei Li, Zhaowei Li, Zheming Li, Hongzhan Lin, Xiaohan Lin, Zongyu Lin, Chengyin Liu, Chenyu Liu, Hongzhang Liu, Jingyuan Liu, Junqi Liu, Liang Liu, Shaowei Liu, T. Y. Liu, Tianwei Liu, Weizhou Liu, Yangyang Liu, Yibo Liu, Yiping Liu, Yue Liu, Zhengying Liu, Enzhe Lu, Haoyu Lu, Lijun Lu, Yashuo Luo, Shengling Ma, Xinyu Ma, Yingwei Ma, Shaoguang Mao, Jie Mei, Xin Men, Yibo Miao, Siyuan Pan, Yebo Peng, Ruoyu Qin, Zeyu Qin, Bowen Qu, Zeyu Shang, Lidong Shi, Shengyuan Shi, Feifan Song, Jianlin Su, Zhengyuan Su, Lin Sui, Xinjie Sun, Flood Sung, Yunpeng Tai, Heyi Tang, Jiawen Tao, Qifeng Teng, Chaoran Tian, Chensi Wang, Dinglu Wang, Feng Wang, Hailong Wang, Haiming Wang, Jianzhou Wang, Jiaxing Wang, Jinhong Wang, Shengjie Wang, Shuyi Wang, Si Wang, Xinyuan Wang, Yao Wang, Yejie Wang, Yiqin Wang, Yuxin Wang, Yuzhi Wang, Zhaoji Wang, Zhengtao Wang, Zhengtao Wang, Zhexu Wang, Chu Wei, Qianqian Wei, Haoning Wu, Wenhao Wu, Xingzhe Wu, Yuxin Wu, Chenjun Xiao, Jin Xie, Xiaotong Xie, Weimin Xiong, Boyu Xu, Jinjing Xu, L. H. Xu, Lin Xu, Suting Xu, Weixin Xu, Xinran Xu, Yangchuan Xu, Ziyao Xu, Jing Xu, Jing Xu, Junjie Yan, Yuzi Yan, Hao Yang, Xiaofei Yang, Yi Yang, Ying Yang, Zhen Yang, Zhilin Yang, Zonghan Yang, Haotian Yao, Xingcheng Yao, Wenjie Ye, Zhuorui Ye, Bohong Yin, Longhui Yu, Enming Yuan, Hongbang Yuan, Mengjie Yuan, Siyu Yuan, Haobing Zhan, Dehao Zhang, Hao Zhang, Wanlu Zhang, Xiaobin Zhang, Yadong Zhang, Yangkun Zhang, Yichi Zhang, Yizhi Zhang, Yongting Zhang, Yu Zhang, Yutao Zhang, Yutong Zhang, Zheng Zhang, Haotian Zhao, Yikai Zhao, Zijia Zhao, Huabin Zheng, Shaojie Zheng, Longguang Zhong, Jianren Zhou, Xinyu Zhou, Zaida Zhou, Jinguo Zhu, Zhen Zhu, Weiyu Zhuang, Xinxing Zu]
year: 2025
venue: "arXiv preprint"
arxiv: "2507.20534"
summary: Introduces Kimi K2, a 1.04-trillion-parameter mixture-of-experts language model with 32.6 billion activated parameters, pretrained on 15.5 trillion tokens with MuonClip and post-trained on agentic data.
review: draft
---

## What it shows

- Kimi K2 is a 1.04-trillion-parameter mixture-of-experts transformer with 32.6 billion parameters active per token, trained on 15.5 trillion tokens with no loss spike (Abstract; Section 2.3, Table 2).
- Its architecture follows DeepSeek-V3, with multi-head latent attention, a hidden dimension of 7168, an expert hidden dimension of 2048, 61 layers of which one is dense, 384 routed experts of which 8 act on each token with 1 shared expert, and 64 attention heads (Section 2.3, Table 2).
- MuonClip combines the Muon optimizer with weight decay, consistent RMS matching and QK-Clip, which rescales the query and key projections of a head whose maximum attention logit exceeds a threshold (Section 2.1, Algorithm 1).
- Pretraining used the WSD schedule: a 500-step warmup, a constant learning rate of 2e-4 for the first 10T tokens and a cosine decay to 2e-5 for the next 5.5T, with weight decay 0.1 and a global batch of 67M tokens; the context was extended to 128k with YaRN (Section 2.5).
- Post-training is supervised fine-tuning on a large instruction set, including synthetically generated agentic tool-use trajectories, followed by a joint reinforcement learning stage with verifiable rewards and a self-critique rubric reward (Sections 3.1 and 3.2).
- The report evaluates Kimi-K2-Instruct in non-thinking mode, without extended reasoning (Section 4.1.1).

## Limits

- The report does not describe the router, the normalization layers, the placement of normalization or the residual stream; the numbers of the architecture above are those of the report or, where it is silent, of the published configuration of the released weights.
- The report gives the parameter count as 1.04 trillion and the activated parameter count as 32.6 billion in Table 2, rounded to 32 billion in the abstract and the introduction.
- The report does not give the head dimensions of the latent attention or the licence of the weights; the model card of the released weights, [[kimi2025modelcard]], gives the Modified MIT licence and describes the Instruct model as a reflex-grade model without long thinking.
