---
type: paper
title: "KERPLE: Kernelized Relative Positional Embedding for Length Extrapolation"
authors: [Ta-Chung Chi, Ting-Han Fan, Peter J. Ramadge, Alexander I. Rudnicky]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2205.09921"
doi: "10.52202/068431-0610"
summary: Proposes KERPLE, which adds a learnable shift-invariant conditionally positive definite kernel of the query-key distance to the attention logits, and reports that its logarithmic variant extrapolates better than prior encodings.
review: draft
---

## What it shows

- Introduces KERPLE, a framework for relative positional embedding that adds a shift-invariant conditionally positive definite (CPD) kernel $\tilde{k}_{r_1,r_2}(s,u)$ of the positional difference to the query-key product before the softmax, with learnable parameters (Section 4, Eq. (1)).
- Shows that a CPD kernel becomes positive definite after adding a large enough constant, and that the constant cancels in the softmax normalization, so the attention retains an inner-product interpretation without its value being needed (Lemma 1, Section 4, Eqs. (2)-(4)).
- Derives from Corollary 1 and Eq. (3) a power variant, whose CPD kernel is $\tilde{k}(s,u) = -r_1|s-u|^{r_2}$ with $r_1>0$ and $0<r_2\le 2$, and a logarithmic variant, whose CPD kernel is $\tilde{k}(s,u) = -r_1\log(1+r_2|s-u|)$ with $r_1,r_2>0$ (Section 4); the offset $c$ belongs to the positive-definite bias kernel $c+\tilde{k}$, not to the CPD kernel $\tilde{k}$.
- Shows that ALiBi is the instance whose bias kernel is the triangle $c-|s-u|$, and relates the logarithmic variant to the log-binning of the T5 relative position bias (Section 4).
- Trains 162M-parameter GPT-NeoX models for 50,000 steps at a training length of 512 tokens on OpenWebText2, GitHub and ArXiv and evaluates them at lengths from 512 to 16384 tokens: the logarithmic variant has perplexity no higher than ALiBi, rotary or sinusoidal at every extrapolation length on all three datasets, is close to T5 at 2048 tokens and shorter, and has lower perplexity than T5 at the longer lengths (Section 5.2, Table 3).
- Reports that the logarithmic variant is 4.4% faster than the power variant and has lower perplexities across all extrapolation lengths and all tasks (Section 5.2); it is 9.7% faster than the T5 bias, 1.6% slower than ALiBi, 7.5% faster than rotary and 3.0% slower than sinusoidal (Table 4).
- Reports that two more complicated kernels, a bias plus a learned weight and a three-parameter logarithmic kernel, do not clearly improve extrapolation over the two-parameter logarithmic variant (Section 5.3, Table 5).
- Plots the learned kernels and finds that the logarithmic variant learns several flat kernels that extend the effective attention window, while the power variant and ALiBi quickly reach very negative values (Section 5.4, Figures 2-4).

> [!notation]
> - $s$ — the position of the query. The source writes `m`.
> - $u$ — the position of the key. The source writes `n`.
> - $r_1$, $r_2$ — the learnable parameters of the bias kernel, one pair for each attention head and shared across layers. The source writes them `r_1` and `r_2`.
> - $c$ — the constant offset that makes a CPD kernel positive definite; it cancels in the softmax.

## Limits

- The main measurements are language-model perplexity on three text datasets at 162M parameters, a training length of 512 tokens and 50,000 training steps (Section 5.1); Appendix A.4 also reports a 1.3B model, a 1024-token training length and Wikitext-103, and the paper reports no downstream task.
- The comparison with the T5 bias is between a two-parameter logarithmic bias per head and T5's 32 learned buckets per head, and the paper notes that its logarithmic kernel cannot learn non-monotonic relations because the log function is monotonic (Section 4).
- The evidence that the logarithmic variant uses more distant token information is the position-wise perplexity comparison with a 512-token window (Section 5.5) and the plots of the learned kernels (Section 5.4).
- The paper proves only that a CPD kernel can be shifted to a positive definite one; it reports the extrapolation of the learned kernels empirically and states no theorem that a trained model extrapolates.
