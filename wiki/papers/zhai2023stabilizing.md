---
type: paper
title: "Stabilizing Transformer Training by Preventing Attention Entropy Collapse"
authors: [Shuangfei Zhai, Tatiana Likhomanenko, Etai Littwin, Dan Busbridge, Jason Ramapuram, Yizhe Zhang, Jiatao Gu, Josh Susskind]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2303.06296"
summary: Tracks attention entropy during training, finds pathologically low entropy accompanies instability, and proves a lower bound falling exponentially in the product of the query-key and input Gram spectral norms.
review: draft
---

## What it shows

- Defines the **attention entropy** of a row of the attention matrix and the average attention entropy of the matrix (Section 3.1).
- Names **entropy collapse** the pathologically low attention entropy that corresponds to highly concentrated attention scores, and reports that low attention entropy is accompanied by high training instability, in the form of oscillating loss or divergence, across vision, translation and speech training, while in language-model training on WikiText-103 no entropy collapse was observed, which the paper attributes (as likely) to the masked attention (Abstract, Section 1 and Appendix G).
- Proves a tight lower bound on the attention entropy of a row in terms of the spectral norm of the product of the key and query matrices, the spectral norm of the Gram matrix of the input sequence, and the sequence length; for large values the minimum attainable entropy decreases exponentially fast in their product (Theorem 3.1).
- Uses a temperature intervention, by sharply reducing the attention temperature at chosen epochs of a ViT-B/16 trained on ImageNet-1k, to investigate a possible causal connection: a drop of attention entropy during warmup is followed by training instability, and a later intervention causes a smaller drop from which training recovers; the paper states that a causal relationship remains unclear (Figure 2, Appendix B and Section 5).
- Proposes [[Spectral normalization|spectral normalization]] with a learned scalar, which the paper calls `\sigma`Reparam, and which prevents entropy collapse and makes training stable without pre-LN, warmup, weight decay or an adaptive optimizer in the ViT-B/16 ImageNet-1k setting (the larger models and one language-model setting use a small weight decay; Section 3.2 and Section 4).

## Limits

- The connection between entropy collapse and instability is an empirical correlation, supported by the temperature interventions; the paper does not prove that low entropy causes instability.
- The lower bound is a function of the spectral norms; it does not say that the spectral norm grows during training, and it is a statement about one attention layer, not about a whole network.
- The claim that the reparameterization prevents collapse and improves stability rests on experiments on ImageNet-1k, SimCLR, machine translation, speech recognition and language modeling, not on a theorem about the trained network.
- The proposed remedy reparameterizes all linear layers of the model it is applied to, and the paper reports its accuracy and stability against the baselines it chose, not a comparison with every other stabilizer.