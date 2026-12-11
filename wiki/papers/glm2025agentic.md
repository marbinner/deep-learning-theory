---
type: paper
title: "GLM-4.5: Agentic, Reasoning, and Coding (ARC) Foundation Models"
authors: [GLM-4.5 Team, Aohan Zeng, Xin Lv, Qinkai Zheng, Zhenyu Hou, Bin Chen, Chengxing Xie, Cunxiang Wang, Da Yin, Hao Zeng, Jiajie Zhang, Kedong Wang, Lucen Zhong, Mingdao Liu, Rui Lu, Shulin Cao, Xiaohan Zhang, Xuancheng Huang, Yao Wei, Yean Cheng, Yifan An, Yilin Niu, Yuanhao Wen, Yushi Bai, Zhengxiao Du, Zihan Wang, Zilin Zhu, Bohan Zhang, Bosi Wen, Bowen Wu, Bowen Xu, Can Huang, Casey Zhao, Changpeng Cai, Chao Yu, Chen Li, Chendi Ge, Chenghua Huang, Chenhui Zhang, Chenxi Xu, Chenzheng Zhu, Chuang Li, Congfeng Yin, Daoyan Lin, Dayong Yang, Dazhi Jiang, Ding Ai, Erle Zhu, Fei Wang, Gengzheng Pan, Guo Wang, Hailong Sun, Haitao Li, Haiyang Li, Haiyi Hu, Hanyu Zhang, Hao Peng, Hao Tai, Haoke Zhang, Haoran Wang, Haoyu Yang, He Liu, He Zhao, Hongwei Liu, Hongxi Yan, Huan Liu, Huilong Chen, Ji Li, Jiajing Zhao, Jiamin Ren, Jian Jiao, Jiani Zhao, Jianyang Yan, Jiaqi Wang, Jiayi Gui, Jiayue Zhao, Jie Liu, Jijie Li, Jing Li, Jing Lu, Jingsen Wang, Jingwei Yuan, Jingxuan Li, Jingzhao Du, Jinhua Du, Jinxin Liu, Junkai Zhi, Junli Gao, Ke Wang, Lekang Yang, Liang Xu, Lin Fan, Lindong Wu, Lintao Ding, Lu Wang, Man Zhang, Minghao Li, Minghuan Xu, Mingming Zhao, Mingshu Zhai, Pengfan Du, Qian Dong, Shangde Lei, Shangqing Tu, Shangtong Yang, Shaoyou Lu, Shijie Li, Shuang Li, Shuang-Li, Shuxun Yang, Sibo Yi, Tianshu Yu, Wei Tian, Weihan Wang, Wenbo Yu, Weng Lam Tam, Wenjie Liang, Wentao Liu, Xiao Wang, Xiaohan Jia, Xiaotao Gu, Xiaoying Ling, Xin Wang, Xing Fan, Xingru Pan, Xinyuan Zhang, Xinze Zhang, Xiuqing Fu, Xunkai Zhang, Yabo Xu, Yandong Wu, Yida Lu, Yidong Wang, Yilin Zhou, Yiming Pan, Ying Zhang, Yingli Wang, Yingru Li, Yinpei Su, Yipeng Geng, Yitong Zhu, Yongkun Yang, Yuhang Li, Yuhao Wu, Yujiang Li, Yunan Liu, Yunqing Wang, Yuntao Li, Yuxuan Zhang, Zezhen Liu, Zhen Yang, Zhengda Zhou, Zhongpei Qiao, Zhuoer Feng, Zhuorui Liu, Zichen Zhang, Zihan Wang, Zijun Yao, Zikang Wang, Ziqiang Liu, Ziwei Chai, Zixuan Li, Zuodong Zhao, Wenguang Chen, Jidong Zhai, Bin Xu, Minlie Huang, Hongning Wang, Juanzi Li, Yuxiao Dong, Jie Tang]
year: 2025
venue: "arXiv preprint"
arxiv: "2508.06471"
summary: The technical report of the GLM-4.5 series, a mixture-of-experts language model with 355B total and 32B active parameters and a compact 106B-parameter version, GLM-4.5-Air, with hybrid thinking and direct-response modes.
review: draft
---

## What it shows

- Presents GLM-4.5, a mixture-of-experts language model with 355 billion total parameters and 32 billion activated parameters, and GLM-4.5-Air, a compact version with 106 billion total and 12 billion activated parameters, both with a thinking and a non-thinking mode (Abstract; Section 1).
- Gives the architecture of both models in Table 1: GLM-4.5-Air has one dense and 45 mixture-of-experts layers plus one multi-token-prediction layer, a hidden dimension of 4096, a dense feed-forward width of 10944, an expert width of 1408, 96 attention heads of dimension 128, 8 key-value heads, 128 routed experts of which 8 act on a token, one shared expert, and no QK-norm.
- Describes the pre-training corpus of webpages, social media, books, papers and code repositories, the mid-training stages that extend the sequence length from 4K to 131,072, and the pre-training hyper-parameters: the Muon optimizer, a warm-up from 0 to 2.5e-4 followed by cosine decay to 2.5e-5, a batch size raised from 16M to 64M tokens, and weight decay 0.1 (Sections 2.2 to 2.4).
- Describes post-training as expert model iteration: supervised fine-tuning, reasoning, agentic and general reinforcement learning on a GRPO objective without the KL term, and self-distillation that merges the expert models into one model with both modes (Sections 3.1 to 3.4).
- Reports benchmark scores on agentic, reasoning and coding tasks for both models, with GLM-4.5 third and GLM-4.5-Air sixth in the average over 12 benchmarks as of 28 July 2025 (Section 1, Figure 1; Section 4).
- The released weights are published with a model card, which gives the MIT licence, the 106 billion and 12 billion parameters and the two reasoning modes ([[zai2025card]]).

## Limits

- The report states the 23 trillion training tokens of the abstract for GLM-4.5, and does not give the number of tokens, the batch size or the data of GLM-4.5-Air separately; its pre-training hyper-parameters are given once for the series.
- The report's Section 2.1 says that the series incorporates QK-norm, while its Table 1 gives QK-norm as No for GLM-4.5-Air, and the published configuration sets `use_qk_norm` to false.
- The report is a technical report: it states no theorem about the architecture or the training, and its benchmark comparisons are measurements at the sizes and dates it reports.
