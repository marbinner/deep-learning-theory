---
type: paper
title: "On Layer Normalization in the Transformer Architecture"
authors:
  - Ruibin Xiong
  - Yunchang Yang
  - Di He
  - Kai Zheng
  - Shuxin Zheng
  - Chen Xing
  - Huishuai Zhang
  - Yanyan Lan
  - Liwei Wang
  - Tie-Yan Liu
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning, PMLR 119:10524–10533"
arxiv: "2002.04745"
summary: Shows that the Post-LN Transformer cannot be trained without learning rate warmup because its gradients at initialization are of fixed scale, that warmup also helps plain SGD, and that the Pre-LN variant needs no warmup and trains faster.
review: draft
---

> [!notation]
> - $T_{\mathrm{warmup}}$ — the number of initial steps over which the learning rate is raised from zero to its maximum; the source writes it `T_warmup`.
> - $\mathrm{lr}(t)$ — the learning rate at step $t$; the source writes it `lr(t)` and its maximum `lr_max`.

## What it shows

- The learning rate warmup stage, in which $\mathrm{lr}(t)$ grows linearly from zero over $T_{\mathrm{warmup}}$ steps (Equation 1), is essential for training the Post-LN Transformer on IWSLT14 German-English: without it the model trained with Adam reaches only 8.45 BLEU, against around 34 with it, and the same holds with vanilla SGD, whose BLEU score is just above zero in 15 epochs without warmup (Section 3.2, Figure 2).
- The optimization is sensitive to $T_{\mathrm{warmup}}$: setting it to 500 gives 31.16 and 2.77 BLEU for two maximum learning rates, against around 34 at 4000 (Section 3.2).
- Warmup is not specific to adaptive optimizers: it helps vanilla SGD too, which suggests the benefit is not for a particular optimizer (Section 3.2).
- Theorem 1: at initialization, under a boundedness condition on the hidden states, the Frobenius norm of the gradient of the last layer is of order $d\sqrt{\log d}$ for the Post-LN Transformer — independent of depth $L$ — and of order $d\sqrt{\log d / L}$ for the Pre-LN Transformer. The paper uses this to argue that the gradient scale is one reason the Post-LN Transformer needs careful learning rate scheduling, and a fixed small learning rate mitigates the problem but converges significantly slower (Section 3.3 and "The critical warm-up stage for Post-LN Transformer").
- The warmup stage can be removed for the Pre-LN Transformer: it reaches performance comparable with Post-LN on IWSLT14 and WMT14, and on BERT pre-training it reaches the validation loss of 500k Post-LN updates in 700k updates, a 40% speed-up (Section 4.2).

## Limits

The warmup results are measured on IWSLT14 and WMT14 machine translation and BERT-style pre-training of transformers, with the Post-LN and Pre-LN variants of the architecture; the sensitivity of the final score to $T_{\mathrm{warmup}}$ and the cost of tuning it are the paper's own caveats (Section 3.2). Theorem 1 is proved for a simplified setting: single-head attention, $d\times d$ weight matrices in every layer, zero initialization of the query and key matrices and Gaussian inputs (Section 3.3). The claim that warmup is needed because the gradients at initialization do not shrink with depth is the paper's hypothesis, supported by gradient measurements rather than by a proof that warmup is the right response to them. The explanation that RAdam removes the need for warmup by controlling the variance of Adam is attributed to Liu et al. (2019a), [[liu2020variance]], which the paper cites but this note does not cite.
