---
type: paper
title: "ST-MoE: Designing Stable and Transferable Sparse Expert Models"
authors: ["Barret Zoph", "Irwan Bello", "Sameer Kumar", "Nan Du", "Yanping Huang", "Jeff Dean", "Noam Shazeer", "William Fedus"]
year: 2022
venue: "arXiv preprint"
arxiv: "2202.08906"
summary: A design guide for stable and transferable sparse mixture-of-experts models, ending in a 269-billion-parameter sparse model compared with a 32-billion-parameter dense Transformer.
review: draft
---

## What it shows

- A sparse mixture-of-experts model with 269B parameters and a computational cost comparable to a 32B dense encoder-decoder Transformer reaches state-of-the-art transfer results on SuperGLUE, ARC, XSum, CNN-DM, WebQA, Natural Questions, Winogrande and ANLI (Abstract).
- Sparse models often suffer from training instabilities worse than those of standard densely activated Transformers, and the paper studies techniques that stabilize them: removing multiplicative interactions, injecting noise and constraining activations and gradients (Section 3).
- The router z-loss is the average over tokens of the square of the logarithm of the sum of the exponentials of the router logits, `L_z(x) = (1/B) sum_i (log sum_j exp(x_j^(i)))^2`, where `B` is the number of tokens and `N` the number of experts; the paper describes it as an adaptation of the z-loss used for final softmax logits in the Mesh TensorFlow codebase (Section 3, Equation 5).
- Adding the router z-loss stabilized all three runs without a loss of quality, while tightening update clipping stabilized all three at a large loss of quality (Table 4).
- The total loss is the cross-entropy plus a load-balance loss with coefficient `c_B` and the router z-loss with coefficient `c_z`, and the chosen coefficient of the router z-loss is `c_z = 0.001` (Section 3, the paragraph after Equation 6).

## Limits

- The paper is an arXiv preprint.
- It studies the router z-loss and the z-losses on attention logits that it mentions; it does not analyze the z-loss of the final softmax beyond attributing it to the Mesh TensorFlow codebase.
