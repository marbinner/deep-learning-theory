---
type: paper
title: "Scaling Laws for Fine-Grained Mixture of Experts"
authors: [Jakub Krajewski, Jan Ludziejewski, Kamil Adamczewski, Maciej Pióro, Michał Krutul, Szymon Antoniak, Kamil Ciebiera, Krystian Król, Tomasz Odrzygóźdź, Piotr Sankowski, Marek Cygan, Sebastian Jaszczur]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:33270-33288"
arxiv: "2402.07871"
summary: "Fits scaling laws for mixture-of-experts language models over parameters, tokens and expert granularity, and derives compute-optimal configurations that beat dense Transformers at every budget."
review: draft
---

## What it shows

- Granularity $G = d_{\mathrm{ff}}/d_{\mathrm{expert}}$ and expansion rate $E = N_{\mathrm{MoE}}/N_{\mathrm{ff}}$ as the two hyperparameters of a mixture-of-experts layer, with $N_{\mathrm{expert}} = G \cdot E$: increasing $G$ splits each expert into smaller experts and routes each token to $G$ of them, leaving the number of active parameters unchanged (Section 4, Eqs. (3)).
- The joint scaling law for the fitted loss, $\ell_{\mathrm{fit}}(N,D,G) = c + (g/G^{\gamma} + a)/N^{\alpha} + b_{\mathrm{tok}}/D^{\beta}$, with $\ell_{\mathrm{fit}}$ the source's `\mathcal{L}`: fitted on more than 100 decoder-only Transformer experiments with 129M to 3.7B parameters, 16B to 130B training tokens and granularities from 1 to 16 at fixed $E = 64$ (Section 5, Eq. (9), Table 1).
- Compute-optimal configurations: a compute-optimal MoE trained with a budget of $10^{20}$ FLOPs matches a dense Transformer trained with a $20\times$ greater budget, and the saving exceeds $40\times$ beyond $10^{25}$ FLOPs (Section 1, Figure 1); the optimal granularity grows with the compute budget, from $G = 8$ at $2.95\times10^{18}$ FLOPs to $G = 64$ at $4.97\times10^{25}$ FLOPs (Table 2).
- Section 6.3, "MoE is always more efficient": with all of $N$, $D$ and $G$ chosen compute-optimal, the gap between dense and sparse models only increases as models scale; the earlier prediction that dense models win beyond about 1T parameters came from fixing the training duration (Section 6.3).
- The standard practice of setting the expert size to mirror the feed-forward layer ($G = 1$) is suboptimal across a broad range of FLOPs (Section 8, Table 2).

## Limits

- The note records the author order of the arXiv version, 2402.07871 (Krajewski first, Ludziejewski second, the two marked equal contribution), which `dlt verify` compares the note against and requires it to follow. The published PMLR record (ludziejewski24a), which is the venue the note names, lists the same twelve names with Ludziejewski first and Krajewski second; the other ten are in the same order in both.
- The scaling law is an empirical fit on decoder-only Transformers up to 3.7B parameters with $E = 64$ fixed; the paper studies $E = 16$ only in an appendix and leaves the joint study of $E$ open (Sections 5 and 7).
- The claim that MoE is always more efficient rests on varying the training duration to be compute-optimal for each model; at fixed training time, dense models can overtake MoE as models grow (Section 6.3).
- The comparison with Clark et al. (2022) is a disagreement between two fits: the paper attributes the earlier conclusion to the fixed dataset size of that study and re-derives the comparison with variable $D$ (Sections 1, 2 and 6.3).
- The cost model counts FLOPs; wall-clock and communication costs depend on the implementation and the hardware (Section 7).

> [!notation]
> - $G$ — the granularity of a mixture-of-experts layer, as the source defines it: the ratio of the feed-forward dimension to the expert hidden dimension, $G = d_{\mathrm{ff}}/d_{\mathrm{expert}}$.
> - $E$ — the expansion rate of the layer, as the source defines it: the ratio of the number of parameters of the mixture-of-experts layer to the number of parameters of the feed-forward layer it replaces.
> - $N_{\mathrm{MoE}}$ — the number of parameters of the mixture-of-experts layer, excluding the parameters of the router, as the source defines it.
> - $N_{\mathrm{ff}}$ — the number of parameters of the feed-forward layer the experts replace, as the source defines it.
> - $N_{\mathrm{expert}}$ — the number of experts of the layer, as the source defines it: $N_{\mathrm{expert}} = G \cdot E$.
> - $d_{\mathrm{ff}}$ — the hidden dimension of the feed-forward layer the experts replace.
> - $d_{\mathrm{expert}}$ — the hidden dimension of one expert.
> - $\ell_{\mathrm{fit}}$ — the fitted loss of the joint scaling law, as a function of the parameters, the tokens and the granularity: the source writes it `\mathcal{L}`, which this wiki renames because $\mathcal{L}(\theta)$ is the training objective here.
> - $N$ — the total number of parameters of the model, as the source defines it.
> - $D$ — the number of training tokens, as the source defines it.
> - $c$ — the irreducible loss of the fitted scaling law: the value the loss approaches as the budget grows.
> - $a$ — the amplitude constant of the parameter term of the fitted law.
> - $b_{\mathrm{tok}}$ — the amplitude constant of the token term of the fitted law: the source writes it `b`, which this wiki renames with a subscript because $b$ is a bias vector in this wiki.
> - $g$ — the amplitude constant of the granularity term of the fitted law.
> - $\alpha$ — the exponent of the parameter term of the fitted law.
> - $\beta$ — the exponent of the token term of the fitted law.
> - $\gamma$ — the exponent of the granularity term of the fitted law.