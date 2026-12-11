---
type: paper
title: "Hyper-Connections."
authors: [Defa Zhu, Hongzhi Huang, Zihao Huang, Yutao Zeng, Yunyao Mao, Banggu Wu, Qiyang Min, Xun Zhou]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2409.19606"
summary: Introduces hyper-connections, which carry several residual streams and mix them by a learned or input-dependent matrix in place of a single residual connection, and reports gains over residual connections in language and vision models.
review: draft
---

## What it shows

- Defines hyper-connections: the input of a layer is a weighted sum of $n$ residual streams, and its output is written back to each stream with a weight of its own, both given by an $(n+1)\times(n+1)$ matrix whose entries are trained, or predicted from the input in dynamic hyper-connections (Section 2.1, Eqs. (1)–(7); Section 2.2, Eqs. (8)–(13)).
- Shows that Pre-Norm and Post-Norm residual connections are hyper-connections with an expansion rate of $n=1$ whose matrices are not trained: the Pre-Norm matrix is constant, and the Post-Norm matrix is computed from the variances and covariance of the layer's input and output (Section 3.1, Eqs. (15)–(16); Appendix G).
- Shows that with $n>1$ the learned matrices can arrange the layers sequentially or in parallel, and in between the two, so that the arrangement is learned with the network (Section 3.2, Eqs. (17)–(19); Appendix H).
- Reports pre-training on 500B tokens of OLMo-1B and OLMo-7B with dynamic hyper-connections at expansion rate 4, with lower V2 and V3 validation loss and higher average downstream accuracy than the residual baselines (Section 4, Tables 1-5), and of OLMoE-1B-7B, with lower training and validation loss and higher accuracy on every downstream benchmark it reports, ARC-Challenge rising from 41.8 to 47.8 (Section 4.4, Table 6, Fig. 9).
- Reports that at expansion rate $n=1$ dynamic hyper-connections do worse than the baseline, that the gain grows from $n=2$ to $n=4$, and that $n=8$ adds little (Section 4.1, Table 1; Appendix F).
- Reports that the extra parameters and computation are negligible: 394,048 extra parameters for OLMo-1B-DHC$\times$4, 0.03349% of the total, and 0.200% more FLOPs per token (Appendix B, Eqs. (21)–(26), Tables 7 and 8).
- Reports vision experiments: in class-conditional image generation with DiT, static hyper-connections at expansion rate 2 reach an FID of 2.18, against 2.36 for the DiT-XL/2 baseline at the same precision and with QK-Norm and 2.13 for a DiT with 50% more parameters, and in image classification with ViT/16 at expansion rate 2, dynamic hyper-connections raise top-1 accuracy on ImageNet from 76.38% to 77.26% for the Base model and from 77.25% to 79.94% for the Large model (Appendix E, Tables 10 and 11).

## Limits

The paper states no theorem about training or generalization: its theoretical part shows which residual variants hyper-connections contain, and the gains are measurements of pre-training runs at the sizes and token counts it reports. It compares against one baseline recipe per model and does not report the variance over seeds, and the vision experiments are in the appendix.

## Note on the title

The paper's title is "Hyper-Connections", with no terminal period. This note writes it with a terminal period only so that it is not identical, ignoring case, to the name of the catalogue entry [[Hyper-connections]]; the citation check treats the two as the same title.
