---
type: paper
title: "Extending Context Window of Large Language Models via Positional Interpolation"
authors: [Shouyuan Chen, Sherman Wong, Liangjian Chen, Yuandong Tian]
year: 2023
venue: arXiv preprint
arxiv: "2306.15595"
summary: Extends the context window of a pretrained rotary-embedding language model by down-scaling its position indices, and bounds the interpolated attention score far below the extrapolated one.
review: draft
---

## What it shows

- Defines Position Interpolation (PI): the position index $m$ of an input is fed to the rotary embedding as $m n_{\text{train}}/n_{\text{new}}$, so that the indices of a longer context window $n_{\text{new}}$ are scaled down into the range $[0, n_{\text{train}})$ the model was pretrained on (Section 2.3, Eq. (4)). It adds no parameters and changes no architecture.
- Writes the rotary attention score $a$ as a trigonometric expansion $a(s) = \mathrm{Re}\left[\sum_{j} h_j \mathrm{e}^{\mathrm{i} s \omega_j}\right]$ in the relative distance $s$, with coefficients $h_j$ built from the query and the key (Eq. (3)), and observes that the family $\{\mathrm{e}^{\mathrm{i}s\omega_j}\}$ can fit the scores well on $[0, n_{\text{train}}]$ while taking much larger values beyond it (Figure 2). This is the paper's account of why direct extrapolation is catastrophic.
- Proves the interpolation bound of Theorem 2.1: for $s$ between two grid points $s_1$ and $s_2$ on which the score is known, the interpolated value differs from the linear interpolation of the two by at most $d_{\text{head}}\,(\max_j |h_j|)\,(s-s_1)(s_2-s)/(8 \log c)$, which at $c = 10000$ and $(s-s_1)(s_2-s) \leq 1/4$ is about $d_{\text{head}} \max_j |h_j| / 294.73$; the extrapolation bound of the rotary paper is numerically at least $2 \max_j|h_j| \, d_{\text{head}}$, so the paper reports the interpolation bound as about $600\times$ smaller than the extrapolation bound in the LLaMA 7B setting.
- Reports that Position Interpolation extends pretrained LLaMA models of 7B to 65B with 1000 fine-tuning steps. Language modelling improves up to 32768 on PG19 for the 7B and 13B models, while on the proof-pile dataset their perplexity is lowest at 16384 and rises again at 32768; the 65B model is extended to 8192. Passkey retrieval reaches the extended window up to 32768 for the 7B model and 16384 for the 33B model; long-document summarization is evaluated at 16384 for the 7B model. Direct fine-tuning moves the effective window from 2048 to 2560 after more than 10000 steps (Sections 1 and 3).
- Reports that the extended models lose little on the original LLaMA benchmarks inside the original 2048-token window, with [[BoolQ]] the exception the paper notes (Table 5).

> [!notation]
> - $n_{\text{train}}$ — the context window the model was pretrained at, in tokens. The source writes `L`.
> - $n_{\text{new}}$ — the extended context window, in tokens. The source writes `L'`.
> - $s$ — the relative distance between the positions of a query and a key.
> - $c$ — the base of the rotary angles, $10000$ in the model the paper extends.
> - $h_j$ — the coefficient of the $j$-th trigonometric basis function in the attention score, built from one query and one key.
> - $a$ — the rotary self-attention score, the real part of the inner product of the two encoded vectors.
> - $\mathrm{Re}$ — the real part of a complex number.
> - $\omega_j$ — the $j$-th rotary angle, $\omega_j = c^{-2j/d_{\text{head}}}$; the source writes `\theta_j`, which the wiki reserves for trainable parameters.
> - $d_{\text{head}}$ — the dimension of one attention head. The source writes `d`.

## Limits

- The bound of Theorem 2.1 compares two upper bounds; the comparison with the extrapolation bound is numerical, the paper reporting the value of a sum it does not close in form (Section 2.3), and the bound holds for the score of one head with the coefficients $h_j$ fixed.
- The extension is verified by perplexity, passkey retrieval and summarization on models fine-tuned at the extended length: the paper does not test a model on a length longer than the one it was fine-tuned at, and its claim that the results "reaffirm" the extrapolation hypothesis of [[vaswani2017attention]] is a reading of the fine-tuning results, not a measurement of extrapolation.
- The position interpolation is applied to the rotary embedding; the paper does not say it works for an absolute encoding, and does not test an encoding other than the one in LLaMA.