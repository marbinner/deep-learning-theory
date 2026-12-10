---
type: paper
title: "Scaling Laws of RoPE-based Extrapolation"
authors: [Xiaoran Liu, Hang Yan, Shuo Zhang, Chenxin An, Xipeng Qiu, Dahua Lin]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.05209"
summary: Fine-tunes rotary-embedding language models with a rotary base smaller or larger than 10000 and finds both improve extrapolation, with 10000 the worst of the two; gives formulas for their extrapolation limits.
review: draft
---

## What it shows

- Reports on LLaMA2 7B and 13B fine-tuned on their original 4K context that the rotary base 10000 gives the worst extrapolation of the bases tried, in both directions: a larger base extends the usable context with a clear limit beyond which perplexity rises sharply, and a smaller base smooths the perplexity curve without such a limit (Sections 2.1, 2.2 and Figure 4).
- Defines the critical dimension for extrapolation (Lemma 1): the number $n_{\text{extra}}$ of dimensions of a head whose rotary period $2\pi/\omega_n$ is no longer than the training length, so that only those dimensions see a whole period of the sine and cosine during training; for LLaMA2 it computes $n_{\text{extra}} = 92$ of $128$. The paper attributes the attention-score explosion beyond the training length to the remaining dimensions, whose positional information is out of distribution during extrapolation.
- States Theorem 1 (the scaling law of smaller bases): reducing the base to $\beta_1 = 2n_{\text{train}}/\pi$, $\beta_2 = n_{\text{train}}/\pi$ or $\beta_3 = n_{\text{train}}/2\pi$ makes the sine and cosine inputs of every dimension span $[0, \pi/2]$, $[0,\pi]$ or $[0,2\pi]$ within the training length, and the paper finds the improvements in extrapolation speed up at those three bases; the theorem sets no extrapolation upper bound for a smaller base.
- States Theorem 2 (the scaling law of larger bases): for a base $\beta > 10000$ tuned at the training length, the extrapolation upper bound is $n_{\text{extra-len}} = 2\pi\,\beta^{n_{\text{extra}} \cdot 2/d_{\text{head}}}$, and the smallest base that reaches a given bound is given in inverse; Figure 7 compares the predicted bound with the length at which perplexity turns in LLaMA2 7B, 13B and 70B.
- Reports three interventions that bear on the account: capping the position index of the last 36 dimensions, running with Dynamic NTK, and removing those dimensions before fine-tuning, which lets a 7B model extrapolate beyond 20K tokens (Section 3.4).
- Reports perplexity of LLaMA2 7B fine-tuned on 16K context and read out to 1M: 51.28 with base 500 and 19.07 with base 500 and log-scaled attention, against 4914.81 with base 1000000 (Table 1).

> [!notation]
> - $n_{\text{train}}$ — the context length the model was pretrained or fine-tuned at, in tokens. The source writes `T_{\text{train}}`.
> - $\beta$ — the rotary base used at fine-tuning, in place of the default $10000$; the source writes the same symbol for its three critical bases.
> - $\omega_n$ — the rotary angle of the $n$-th pair of head dimensions, $\omega_n = 10000^{-2n/d_{\text{head}}}$ for the default base; the source writes `\theta_n`.
> - $n_{\text{extra}}$ — the critical dimension for extrapolation, the number of head dimensions whose rotary period fits the training length. The source writes `d_{\text{extra}}`.
> - $n_{\text{extra-len}}$ — the context length up to which the paper's formula for a larger base predicts the model keeps extrapolating. The source writes `T_{\text{extra}}`.
> - $d_{\text{head}}$ — the dimension of one attention head. The source writes `d`.

## Limits

- The two theorems are stated for a rotary-embedding language model fine-tuned at its original training length; the paper's evidence is perplexity on Books3 and one synthetic retrieval task on LLaMA2 7B, 13B and 70B, and it calls the agreement between the predicted bound and the measured turning points "remarkable alignment" rather than a fit with error bars.
- The critical dimension is a count of dimensions whose period fits the training length; the paper's account of why the remaining dimensions break extrapolation rests on attention-score plots (Figures 6 and 8) and on three interventions, which the paper calls compelling evidence for the correlation between the critical dimension, the attention-score shifts and the extrapolation upper bound.
- The paper's own body text distinguishes its "scaling laws" from the power laws of model and data size: they are relations between the rotary base, the tuning length and the context limit.