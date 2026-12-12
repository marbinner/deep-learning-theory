---
type: paper
title: "InternLM2 Technical Report"
authors: ["Zheng Cai", "Maosong Cao", "Haojiong Chen", "Kai Chen", "Keyu Chen", "Xin Chen", "Xun Chen", "Zehui Chen", "Zhi Chen", "Pei Chu", "Xiaoyi Dong", "Haodong Duan", "Qi Fan", "Zhaoye Fei", "Yang Gao", "Jiaye Ge", "Chenya Gu", "Yuzhe Gu", "Tao Gui", "Aijia Guo", "Qipeng Guo", "Conghui He", "Yingfan Hu", "Ting Huang", "Tao Jiang", "Penglong Jiao", "Zhenjiang Jin", "Zhikai Lei", "Jiaxing Li", "Jingwen Li", "Linyang Li", "Shuaibin Li", "Wei Li", "Yining Li", "Hongwei Liu", "Jiangning Liu", "Jiawei Hong", "Kaiwen Liu", "Kuikun Liu", "Xiaoran Liu", "Chengqi Lv", "Haijun Lv", "Kai Lv", "Li Ma", "Runyuan Ma", "Zerun Ma", "Wenchang Ning", "Linke Ouyang", "Jiantao Qiu", "Yuan Qu", "Fukai Shang", "Yunfan Shao", "Demin Song", "Zifan Song", "Zhihao Sui", "Peng Sun", "Yu Sun", "Huanze Tang", "Bin Wang", "Guoteng Wang", "Jiaqi Wang", "Jiayu Wang", "Rui Wang", "Yudong Wang", "Ziyi Wang", "Xingjian Wei", "Qizhen Weng", "Fan Wu", "Yingtong Xiong", "Chao Xu", "Ruiliang Xu", "Hang Yan", "Yirong Yan", "Xiaogui Yang", "Haochen Ye", "Huaiyuan Ying", "Jia Yu", "Jing Yu", "Yuhang Zang", "Chuyu Zhang", "Li Zhang", "Pan Zhang", "Peng Zhang", "Ruijie Zhang", "Shuo Zhang", "Songyang Zhang", "Wenjian Zhang", "Wenwei Zhang", "Xingcheng Zhang", "Xinyue Zhang", "Hui Zhao", "Qian Zhao", "Xiaomeng Zhao", "Fengzhe Zhou", "Zaida Zhou", "Jingming Zhuo", "Yicheng Zou", "Xipeng Qiu", "Yu Qiao", "Dahua Lin"]
year: 2024
venue: "arXiv preprint, arXiv:2403.17297"
arxiv: "2403.17297"
summary: "The technical report of InternLM2, Shanghai AI Laboratory's open-weight language models at 1.8B, 7B and 20B parameters, with grouped-query attention, a data pipeline and a conditional online RLHF stage."
review: draft
---

## What it shows

- Presents InternLM2, an open-source dense Transformer language model at 1.8B, 7B and 20B parameters, built on the LLaMA architecture with [[RMSNorm]], [[SwiGLU]] and [[Grouped-query attention]], and releases checkpoints before and after a capability-specific enhancement stage and after each alignment stage (Abstract, Section 1, Section 2.2).
- Gives the hyper-parameters of the three sizes in Table 3: the 20B model has 48 layers, a width of 6,144, 8 key-value heads and 6 query heads per key-value head, a learning rate of $3\times10^{-4}$ and a batch size of 5M, and all sizes are trained with [[AdamW]] at first- and second-moment decays of 0.9 and 0.95, a constant of 0.00000001 and weight decay 0.1, with a cosine decay to 10% of the maximum learning rate (Section 3.2.2).
- Describes the pre-training data: text from web pages, papers, patents and books in English and Chinese, with the bytes of the sources that Table 1 lists, books, technical literature and web pages, the patents not broken out; code from GitHub and public datasets, scored for quality and sorted by dependency; and long-context texts filtered by length, statistics and perplexity (Sections 3.1.1 to 3.1.3).
- Describes three pre-training phases for all sizes, on 2.0 to 2.6 trillion tokens in all: 4K-context training for about 90% of the steps, a 32K phase for about 9% of the steps with the RoPE base raised from 50,000 to 1,000,000, and a capability-specific enhancement phase on 24.4 billion tokens (Section 3.3, Table 4).
- Reports that, by positional-encoding extrapolation, the model answers the single-needle retrieval task in the "Needle-in-a-Haystack" test within 200k-token contexts (Abstract, Section 1, Section 5.2.6 and Figure 13).
- Describes the alignment stage: supervised fine-tuning on 10 million instruction instances, then Conditional OnLine RLHF, in which one conditional reward model is steered by system prompts to model several preferences and [[Proximal policy optimization|PPO]] runs for three online rounds against it, with a focal ranking loss and a logarithmic penalty on the reward scores (Sections 4.1, 4.2).
- Reports evaluations of the base and chat models on six dimensions and 30 benchmarks (Section 5).

## Limits

- The report is a technical report of its own models: it states architectures, training settings and measured scores, and proves no theorem.
- The number of pre-training tokens is given only as a range for the three sizes together, 2.0T to 2.6T, and not for the 20B model alone (Section 3.3).
- The 200k context is reported for the needle test after positional-encoding extrapolation (Section 1; Section 5.2.6 and Figure 13), not as the length the models were trained on; Section 3.3.2 trains on 32K contexts, and the released configuration sets `max_position_embeddings` to 32,768 (config.json).
