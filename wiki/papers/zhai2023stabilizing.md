---
type: paper
title: "Stabilizing Transformer Training by Preventing Attention Entropy Collapse"
authors: [Shuangfei Zhai, Tatiana Likhomanenko, Etai Littwin, Dan Busbridge, Jason Ramapuram, Yizhe Zhang, Jiatao Gu, Josh Susskind]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2303.06296"
summary: Tracks the attention entropy of transformers during training, finds that pathologically low entropy accompanies instability, and proves a lower bound that falls exponentially in the query-key spectral norm.
review: draft
---

## What it shows

- Defines the **attention entropy** of a row of the attention matrix and the average attention entropy of the matrix (Section 3.1).
- Names **entropy collapse** the pathologically low attention entropy that corresponds to highly concentrated attention scores, and reports that low attention entropy is accompanied by high training instability, in the form of oscillating loss or divergence, across vision, translation and speech training, while language-model training shows no observed entropy collapse (Abstract, Section 1 and Appendix G).
- Proves a tight lower bound on the attention entropy of a row in terms of the spectral norm of the product of the key and query matrices, the spectral norm of the Gram matrix of the input sequence, and the sequence length; for large values the minimum attainable entropy decreases exponentially fast in their product (Theorem 3.1).
- Uses a temperature intervention, by sharply reducing the attention temperature at chosen epochs of a ViT-B/16 trained on ImageNet-1k, to investigate a possible causal connection: a drop of attention entropy during warmup is followed by training instability, and a later intervention causes a smaller drop from which training recovers; the paper states that a causal relationship remains unclear (Figure 2 and Appendix B).
- Proposes the spectral normalization with a learned scalar that it calls the reparameterization, which prevents entropy collapse and makes training stable in the settings tried: without warmup, weight decay, layer normalization or adaptive optimizers for the vision transformer, without warmup or adaptive optimizers for speech, and stabilizing deep post-LN and DeepNorm models in machine translation (Abstract, Section 3.2 and Section 4).

## Limits

- The connection between entropy collapse and instability is an empirical correlation, supported by the temperature interventions; the paper does not prove that low entropy causes instability.
- The lower bound is a function of the spectral norms; it does not say that the spectral norm grows during training, and it is a statement about one attention layer, not about a whole network.
- The claim that the reparameterization prevents collapse and improves stability rests on experiments on ImageNet-1k, SimCLR, machine translation, speech recognition and language modeling, not on a theorem about the trained network.
- The proposed remedy changes all linear layers, and the paper reports its accuracy and stability against the baselines it chose, not a comparison with every other stabilizer.