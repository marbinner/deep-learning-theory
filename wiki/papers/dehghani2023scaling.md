---
type: paper
title: "Scaling Vision Transformers to 22 Billion Parameters"
authors: [Mostafa Dehghani, Josip Djolonga, Basil Mustafa, Piotr Padlewski, Jonathan Heek, Justin Gilmer, Andreas Steiner, Mathilde Caron, Robert Geirhos, Ibrahim Alabdulmohsin, Rodolphe Jenatton, Lucas Beyer, Michael Tschannen, Anurag Arnab, Xiao Wang, Carlos Riquelme, Matthias Minderer, Joan Puigcerver, Utku Evci, Manoj Kumar, Sjoerd van Steenkiste, Gamaleldin F. Elsayed, Aravindh Mahendran, Fisher Yu, Avital Oliver, Fantine Huot, Jasmijn Bastings, Mark Patrick Collier, Alexey Gritsenko, Vighnesh Birodkar, Cristina Vasconcelos, Yi Tay, Thomas Mensink, Alexander Kolesnikov, Filip Pavetić, Dustin Tran, Thomas Kipf, Mario Lučić, Xiaohua Zhai, Daniel Keysers, Jeremiah Harmsen, Neil Houlsby]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2302.05442"
summary: Trains ViT-22B, a vision transformer of 22 billion parameters, and reports that its training diverges from extremely large attention logits, which query-key normalization by layer normalization of the queries and keys prevents.
review: draft
---

## What it shows

- It reports that scaling the default ViT architecture produced divergent training loss after a few thousand steps at Adam $10^{-3}$, for models with around 8B parameters (Section 2 "QK Normalization"; Appendix B), and attributes the instability to extremely large values in the attention logits, which give almost one-hot attention weights with near-zero entropy.
- It adopts QK normalization, the approach of Gilmer et al. (2023): LayerNorm applied to the queries and keys before the dot-product attention computation, keeping the scaling by the square root of the query/key dimension that the attention of [[Scaled dot-product attention]] uses (Section 2 "QK Normalization"). The paper reports that on an 8B-parameter model this normalization prevents the divergence due to uncontrolled attention logit growth (Section 2, Figure 1), and that the higher learning rate $10^{-3}$ remains stable with it while models trained without it reduce the learning rate with scale, with the benefits growing with scale (Appendix B, Figure 11).
- It reports that the bias terms were removed from the QKV projections and that all LayerNorms were applied without bias and centering, which improved accelerator utilization by 3% without quality degradation (Section 2 "Omitting biases on QKV projections and LayerNorms").
- It transfers the pretrained model to image classification, dense prediction and video classification tasks, reports zero-shot results via locked-image tuning, and reports on fairness, human alignment, calibration and distillation (Sections 4.2 to 4.5).

## Limits

- The instability and its cause are reported as observations at one scale of a family of models, not isolated experimentally: the paper does not vary the learning rate to separate the causes, and the claim that QK normalization enables the higher learning rate at scale is a comparison of two training configurations (Appendix B).
- The paper gives no ablation of the LayerNorm form itself.