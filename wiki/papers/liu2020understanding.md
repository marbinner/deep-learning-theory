---
type: paper
title: "Understanding the Difficulty of Training Transformers"
authors:
  - Liyuan Liu
  - Xiaodong Liu
  - Jianfeng Gao
  - Weizhu Chen
  - Jiawei Han
year: 2020
venue: "Proceedings of the 2020 Conference on Empirical Methods in Natural Language Processing (EMNLP), 5747–5763"
arxiv: "2004.08249"
summary: Attributes the instability of the Post-LN Transformer at initialization to an amplification effect — output change growing with depth — and connects warmup to the small learning rate that damps it.
review: draft
---

> [!notation]
> - $N$ — the number of layers of the transformer; the source writes it `N`, which the wiki reserves for the training-set size.
> - $\beta_{i,i}$ — the dependence of layer $i$ of the transformer on its own residual branch; the source writes it `β_{i,i}`.
> - $C$ — a constant related to network derivatives that sets the size of the per-layer parameter-gradient fluctuation in Theorem 2 of the source; the source writes it `C`.

## What it shows

- Theorem 2: at initialization, for a transformer whose layer dependencies do not change under a parameter perturbation, the variance of the output change caused by the perturbation is estimated as $\sum_{i=1}^{N}\beta_{i,i}^{2}C$ with $C$ a constant; the output change of Pre-LN is $O(\log N)$ and of Post-LN is $O(N)$ (Corollaries 1 and 2), an amplification effect the paper verifies empirically with $R^{2}=0.99$ (Section 4.2).
- The paper attributes the need for warmup to the unstable adaptive learning rates in the early stage of training (citing its own earlier work), and notes that warmup has also been found useful for vanilla SGD (citing Xiong et al.) (Section 5.2).
- Theorem 2's constant $C$ is related to network derivatives and would be smaller as training advances, which the paper reads as an explanation of why warmup is also helpful for the standard SGD (Section 4.2, with the derivation in Appendix B).
- Warmup alone cannot neutralize the instability of Post-LN: 18-layer Post-LN training still fails after extending the warmup phase from 8 thousand updates to 16, 24 and 32 thousand (Section 5.2).
- The paper's adaptive initialization method, Admin, stabilizes Post-LN training without warmup and outperforms Pre-LN on IWSLT'14 (Section 4.3, Figure 10).

## Limits

The amplification theorem is stated for a transformer at initialization under the condition that the layer dependencies stay the same after a parameter change, a condition the paper itself relaxes when replacing the random noise by an Adam update, which weakens the correlation ($R^{2}=0.75$) (Section 4.2). The connection between warmup and the output shift is argued and measured, not proved: the paper says it conjectures the large output shift of Post-LN results in unstable training (Section 4.2), and the claim that the constant $C$ shrinks as training advances refers to a derivation in Appendix B without a theorem statement. The experiments are on IWSLT'14 De-En (6-layer Transformer-small) and WMT'14 En-De (6-, 12- and 18-layer Transformer-base) machine translation, plus a 60-layer-encoder/12-layer-decoder Admin run on WMT'14 En-Fr. The explanation that warmup controls the variance of Adam's adaptive learning rates comes from RAdam ([[liu2020variance]]), which the paper's own Section 5.2 acknowledges ("Our previous work Liu et al. (2020a) establishes that the need for warmup comes from the unstable adaptive learning rates in the early stage"), as its citation list shows ("Liu et al. (2020a) Liyuan Liu, Haoming Jiang, Pengcheng He, Weizhu Chen, Xiaodong Liu, Jianfeng Gao, and Jiawei Han. 2020a. On the variance of the adaptive learning rate and beyond. In ICLR").
