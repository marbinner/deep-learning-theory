---
type: paper
title: "Attention Residuals."
authors: [Kimi Team, Guangyu Chen, Yu Zhang, Jianlin Su, Weixin Xu, Siyuan Pan, Yaoyu Wang, Yucheng Wang, Guanduo Chen, Bohong Yin, Yutian Chen, Junjie Yan, Ming Wei, Y. Zhang, Fanqing Meng, Chao Hong, Xiaotong Xie, Shaowei Liu, Enzhe Lu, Yunpeng Tai, Yanru Chen, Xin Men, Haiqing Guo, Y. Charles, Haoyu Lu, Lin Sui, Jinguo Zhu, Zaida Zhou, Weiran He, Weixiao Huang, Xinran Xu, Yuzhi Wang, Guokun Lai, Yulun Du, Yuxin Wu, Zhilin Yang, Xinyu Zhou]
year: 2026
venue: "arXiv preprint"
arxiv: "2603.15031"
summary: Proposes Attention Residuals, which replace the fixed sum of a residual connection with softmax attention over earlier layer outputs along the depth of a network, and a blockwise variant that attends over block summaries.
review: draft
---

## What it shows

- Defines full Attention Residuals: the input to layer $l$ is a softmax-weighted sum of the token embedding and the outputs of the preceding layers, with weights from a learned pseudo-query of that layer and RMS-normalized keys (Section 3, Eq. (1); Section 3.1, Eqs. (2)–(4)).
- Defines Block Attention Residuals, which partition the layers into blocks, sum the layer outputs within each block, and attend over the block representations, reducing the stored representations from one per layer to one per block (Section 3.2).
- Reports scaling-law experiments on five model sizes, where full and block Attention Residuals reach lower validation loss than a PreNorm baseline at every size, and block Attention Residuals with about eight blocks matches the baseline trained with $1.25\times$ more compute (Section 5.1, Table 2, Figure 4).
- Reports ablations on a 16-layer model: input-dependent mixing beats input-independent mixing, softmax beats sigmoid, RMSNorm on the keys helps, and multi-head depth aggregation hurts (Section 5.3, Table 4).
- Reports that integrating Block Attention Residuals into the [[Kimi Linear 48B-A3B|Kimi Linear]] architecture, a 48B-parameter mixture-of-experts model with 3B activated parameters pre-trained on 1.4T tokens, lowers validation loss and matches or improves on every evaluated downstream benchmark over the baseline (Section 5.2, Table 3).

## Limits

The paper is a technical report: it states no theorem about why depth-wise attention helps, and its account of the gain is an empirical comparison of training runs. The scaling-law fits and the ablations are measurements at the sizes and compute budgets reported there, and the downstream comparison is one model against one baseline under the same recipe. The paper does not report whether the gain persists on other data or other architectures, and it does not give a convergence or generalization guarantee for either variant.

## Note on the title

The paper's title is "Attention Residuals", with no terminal period. This note writes it with a terminal period only so that it is not identical, ignoring case, to the name of the catalogue entry [[Attention residuals]]; the citation check treats the two as the same title.
