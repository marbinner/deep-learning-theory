---
type: result
summary: Fitting scaling laws over parameters, training tokens and expert granularity, a compute-optimal mixture-of-experts matches a dense transformer at 20 to 40 times less compute, and the gap grows with the budget.
rigor: empirical
provenance: published
source: "[[krajewski2024scaling]]"
locator: "Section 1, Figure 1, Table 2, Section 6.3"
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of mixture of experts]]", "[[Scaling laws for mixture of experts]]"]
review: draft
---

Over more than 100 experiments on decoder-only transformers from 129M to 3.7B parameters with 16B to 130B training tokens, the source fits a scaling law over the number of parameters $N$, the number of training tokens $D$ and a new hyperparameter, the granularity $G = d_{\mathrm{ff}}/d_{\mathrm{expert}}$, with $G = 1$ the standard setting in which each expert mirrors the feed-forward layer. From the fit it derives compute-optimal configurations: a compute-optimal mixture-of-experts model trained with a budget of $10^{20}$ FLOPs matches the quality of a dense transformer trained with a $20\times$ greater budget, and the saving rises steadily, exceeding $40\times$ beyond a budget of $10^{25}$ FLOPs. The optimal granularity grows with the compute budget, from $G = 8$ at $3\times10^{18}$ FLOPs to $G = 64$ at $5\times10^{25}$ FLOPs, and the standard practice $G = 1$ is suboptimal across a broad range of budgets. With all of $N$, $D$ and $G$ chosen compute-optimal, the gap between dense and sparse models only increases as models scale, contrary to the earlier prediction that dense models win beyond about one trillion parameters (Section 6.3 of the source).

```quote
Our results suggest that a compute-optimal MoE model trained with a budget of $10^{20}$ FLOPs will achieve the same quality as a dense Transformer trained with a $20\times$ greater computing budget, with the compute savings rising steadily, exceeding $40\times$ when budget of $10^{25}$ FLOPs is surpassed (see Figure 1). Importantly, we show that the standard practice of fixing the size of experts in MoE to be the same as feed-forward layer is almost never optimal.
```

> [!notation]
> - $G$ — the granularity of a mixture-of-experts layer: the ratio of the feed-forward dimension to the expert hidden dimension, $G = d_{\mathrm{ff}}/d_{\mathrm{expert}}$.
> - $d_{\mathrm{ff}}$ — the hidden dimension of the feed-forward layer the experts replace.
> - $N$ — the total number of parameters of the model, as the source defines it.
> - $D$ — the number of training tokens, as the source defines it.

## Method

The source trains decoder-only transformers with every feed-forward component replaced by a mixture-of-experts layer, at granularities logarithmically spaced between 1 and 16 and at fixed expansion rate $E = 64$, and fits the joint law $\ell_{\mathrm{fit}}(N, D, G) = c + (g/G^{\gamma} + a)/N^{\alpha} + b_{\mathrm{tok}}/D^{\beta}$ (Eq. (9) of the source, Table 1). The compute-optimal configurations are the minimizers of the fitted loss at fixed FLOPs; Table 2 of the source lists them for budgets from $10^{18}$ to $10^{26}$ FLOPs, and Figure 1 compares the resulting curves with the dense transformer.

> [!notation]
> - $\ell_{\mathrm{fit}}$ — the fitted loss of the joint scaling law, as a function of the parameters, the tokens and the granularity: the source writes it `\mathcal{L}`, which this wiki renames because $\mathcal{L}(\theta)$ is the training objective here.
> - $E$ — the expansion rate of the mixture-of-experts layer: the ratio of the number of parameters of the layer to the number of parameters of the feed-forward layer it replaces.
> - $c$ — the irreducible loss of the fitted scaling law: the value the loss approaches as the budget grows.
> - $a$ — the amplitude constant of the parameter term of the fitted law.
> - $g$ — the amplitude constant of the granularity term of the fitted law.
> - $\gamma$ — the exponent of the granularity term of the fitted law.
> - $\alpha$ — the exponent of the parameter term of the fitted law.
> - $\beta$ — the exponent of the token term of the fitted law.
> - $b_{\mathrm{tok}}$ — the amplitude constant of the token term of the fitted law: the source writes it `b`, which this wiki renames with a subscript because $b$ is a bias vector in this wiki.

## Remarks

- The scaling law is an empirical fit on models up to 3.7B parameters with the expansion rate $E = 64$ fixed; the source studies $E = 16$ only in an appendix and leaves the joint study of $E$ open (Sections 5 and 7 of the source).
- The claim that the mixture is always more efficient rests on varying the training duration to be compute-optimal for each model; at fixed training time, dense models can overtake as models grow (Section 6.3 of the source).
- The comparison with Clark et al. (2022) is a disagreement between two fits: the source attributes the earlier conclusion that dense models win beyond about one trillion parameters to the fixed dataset size of that study, and re-derives the comparison with variable $D$ (Sections 1, 2 and 6.3 of the source).
- The cost model counts FLOPs; wall-clock and communication costs depend on the implementation and the hardware (Section 7 of the source).
- The source's claim of "always" is stated within the settings its fits cover, decoder-only transformers with the granularity and expansion rates it studies; it is not a theorem.