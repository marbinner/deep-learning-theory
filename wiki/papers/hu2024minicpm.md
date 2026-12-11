---
type: paper
title: "MiniCPM: Unveiling the Potential of Small Language Models with Scalable Training Strategies"
authors: [Shengding Hu, Yuge Tu, Xu Han, Chaoqun He, Ganqu Cui, Xiang Long, Zhi Zheng, Yewei Fang, Yuxiang Huang, Weilin Zhao, Xinrong Zhang, Zheng Leng Thai, Kaihuo Zhang, Chongyi Wang, Yuan Yao, Chenyang Zhao, Jie Zhou, Jie Cai, Zhongwu Zhai, Ning Ding, Chao Jia, Guoyang Zeng, Dahai Li, Zhiyuan Liu, Maosong Sun]
year: 2024
venue: "arXiv preprint"
arxiv: "2404.06395"
summary: Introduces the MiniCPM family of small language models, trained with the warmup-stable-decay learning-rate schedule and a two-stage pre-training strategy.
review: draft
---

> [!notation]
> - $T_{\mathrm{stable}}$ — the step at which the stable stage ends in the paper's Equation 1; the paper writes it `T`, and its warmup ends at `W` and the run at `S`.
> - $f_{\mathrm{decay}}$ — the decreasing factor of the decay stage in the paper's Equation 1, $0 < f_{\mathrm{decay}} \le 1$; in the released models the paper sets it to `0.5^{(s-S)/T}` with `T` equal to 5000 steps.

## What it shows

- The warmup-stable-decay (WSD) learning-rate scheduler (Section 4.2, Equation 1): the rate rises linearly over a warmup stage, stays constant at the maximum through a stable stage of any length, and then falls by a decreasing factor over a remaining decay stage, so that training does not need a pre-specified total number of steps.
- The training loss of the small models falls sharply during the decay stage, reaching or going below the loss of a cosine schedule of the same total length (Section 4.3, Figure 5), and a decay of about 10% of the total tokens is enough to reach the best results, while 2.5% falls short (Section 4.3, Figure 5; the paper's text cites Figure 6 for both, while its captions number the sudden-decrease figure 5 and the continuous-training figure 6).
- A checkpoint of the stable stage can be resumed with the same constant rate and trained further, and the decay can then be run again from it, which lets the data-model scaling law be measured at linear rather than quadratic cost (Sections 4.3 and 4.5).
- With WSD the fitted compute-optimal data-to-model ratio is much higher than Chinchilla's: on average the data size is 192 times the model size, against 20 in Hoffmann et al. 2022 (Section 4.5).
- Mixing diverse high-quality and instruction-tuned data into the decay (annealing) phase gives larger benchmark gains than the same data only in a later supervised fine-tuning stage (Section 5, Table 1), which motivates the two-stage strategy: coarse large-scale data in the stable stage, high-quality data mixed in during the decay.
- In the released MiniCPM-1.2B and 2.4B models the decay stage uses exponential annealing, the decay factor `0.5^{(s-S)/T}` of Equation 1 with `T` set to 5000 steps (20B tokens) and a maximum learning rate of 0.01 (Section 6.2).

## Limits

- The schedule is stated for language-model pre-training and its claims are measured on models of 0.036B to 2.4B parameters; the paper proves nothing about it.
- The paper's explanation of the loss drop in the decay stage is a brief analysis through checkpoint updates and gradient statistics (Section 4.4), not a theory.
- The estimate of the compute-optimal data-to-model ratio is derived from the fitted scaling law, and the paper says its comparison with Llama 2 is only a rough one.
