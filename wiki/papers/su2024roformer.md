---
type: paper
title: "RoFormer: Enhanced Transformer with Rotary Position Embedding"
authors: [Jianlin Su, Murtadha Ahmed, Yu Lu, Shengfeng Pan, Wen Bo, Yunfeng Liu]
year: 2024
venue: "Neurocomputing 568, 127063"
arxiv: "2104.09864"
doi: 10.1016/j.neucom.2023.127063
summary: Introduces the rotary position embedding, which rotates the query and the key of each attention head by an angle proportional to the position, and reports faster pre-training and better long-text results for a transformer built with it.
review: draft
---

## What it shows

- Asks that the inner product of a query at position $\mathrm{pos}_{\mathrm{q}}$ and a key at position $\mathrm{pos}_{\mathrm{k}}$ depend on the two word embeddings and on the relative position alone, and derives from it the [[RoPE|rotary position embedding]]: the query and the key are rotated by an angle proportional to the position, the angle of the $j$-th pair of coordinates being $\omega_j = c^{-2j/d_{\text{head}}}$ with $c = 10000$ (Section 3.1, Eq. (11); Section 3.2, Eqs. (14)–(15)). The derivation for a head of dimension two is in Section 3.4.1.
- Shows that the rotation matrix is orthogonal, so the inner product of an encoded query and an encoded key depends on the positions only through $\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}}$, and the encoding is stable (Section 3.2, Eq. (16)).
- Argues that the geometric sequence of angles gives a long-term decay of the inner product as the relative distance grows: it bounds the inner product by the largest change between consecutive pairwise products of the query and key coordinates, times the sum of the absolute partial sums of the complex exponentials, and notes that the average of those partial sums decays with the relative distance, as Figure 2 shows (Sections 3.3 and 3.4.3).
- Shows that the rotation leaves the norm of a query or a key unchanged, so the embedding can be carried into linear attention by rotating the outputs of the non-negative feature maps (Section 3.3, Eq. (19)).
- Reports that on WMT 2014 English-to-German the model with RoPE reaches 27.5 BLEU against 27.3 for the transformer base (Table 1); that replacing the sinusoidal encoding of BERT with RoPE gives faster convergence of the masked-language-modelling loss (Figure 3, left); that fine-tuning on six GLUE tasks beats BERT on three of the six (Table 2); that a 12-layer PerFormer with RoPE converges faster on enwik8 (Figure 3, right); and that on CAIL2019-SCM a Chinese model pretrained with RoPE reaches 69.79% test accuracy at a cut-off of 1024 against 68.29% at 512 (Table 5).
- States its own limitations: it has no thorough explanation of why it converges faster than models with other encodings, and no faithful explanation of its better performance on long texts (Section 4.5.5).

> [!notation]
> - $\mathrm{pos}_{\mathrm{q}}$ — the position of the query of one attention head.
> - $\mathrm{pos}_{\mathrm{k}}$ — the position of the key of one attention head.
> - $d_{\text{head}}$ — the dimension of one attention head. The source writes `d` for the dimension of the word embedding and of the query or key; this note applies the construction per head.
> - $\omega_j$ — the $j$-th rotary angle, $\omega_j = c^{-2j/d_{\text{head}}}$.
> - $c$ — the rotary base, the constant of the angles, $10000$ in the original form.

## Limits

- The long-term decay is stated as a property that one can prove, but the paper's argument bounds the inner product by a quantity it then evaluates numerically in Figure 2; it gives no closed form for the decay.
- The experiments compare against the transformer base, BERT and PerFormer under the authors' own training settings; the GLUE comparison favours RoFormer on three of six tasks and BERT on the other three, and the paper reports no variance over runs.
- The paper does not test extrapolation beyond the lengths the model was trained on: the Chinese model is pre-trained in stages with maximum lengths up to 1536 (Table 4) and evaluated at 512 and 1024 (Table 5).
