---
type: result
summary: "On autoregressive transformers from 85M to 1.2B parameters on C4, the critical batch size grows with the number of training tokens and is nearly invariant in the model size at a fixed token count."
rigor: empirical
provenance: published
source: "[[zhang2024does]]"
locator: "Section 3.2, Section 3.3 and Figure 1"
quantity: ["[[Critical batch size (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Adam]]"]
unreported: [initialization, objective, regime]
about: ["[[Critical batch size]]"]
review: draft
---

Training autoregressive transformer language models on the [[C4]] corpus from 85M to 1.2B parameters, the [[Critical batch size (definition)|critical batch size]] — measured as the batch size at which reaching a target validation loss costs 20% more steps than the linear extrapolation from the optimal batch size (Definition 1 of the source) — grows with the number of training tokens and barely grows with the model size at a fixed token count. Fitting $B^\star$ against the model size $N$ (in millions) at the Chinchilla-optimal token count gives $B^\star = 93.20\, N^{0.47}$; the same fit at a fixed data size, where every model is trained to the target loss of a 151M model, gives $B^\star = 621.341\, N^{0.087}$, weakly dependent on the model size. At a fixed model size (302M), enlarging the number of tokens trained on raises the critical batch size, and models of different sizes trained on the same token count have similar critical batch sizes.

```quote
Overall, we observe an increase in CBS when scaling up in compute-optimal training: In Figure 1 (left), we have target losses selected according to chinchilla steps and we fit the power law of critical batch size with respect to model sizes $N$ (in million) as $B^{*}=93.20*N^{0.47}$. [...] Moreover, we fit a scaling law with respect to model size thereafter Figure 1 (bottom right): keeping the data size fixed leads to a scaling law $B^{*}=621.341*N^{0.087}$ weakly dependent on model size. [...] Therefore, we can qualitatively understand that the increase of CBS is likely to be agnostic to model sizes but due to the increase in training duration.
```

> [!notation]
> - $B^\star$ — the critical batch size of the source, its 20%-overhead definition (Definition 1 of [[zhang2024does]]).
> - $N$ — the model size of the source, in millions of parameters; the wiki reserves $p$ for the number of trainable parameters.

## Method

The source trains autoregressive transformers (decoder-only, 85M to 1.2B parameters) on C4 with Adam at a constant learning rate with exponential weight averaging, context length 512, and a fixed batch size of 256 for the reference runs, tuning the learning rate, momentum and the averaging decay at every batch size (Appendices A and B). For each batch size the number of steps to a target validation loss is read off the training curves, the pairs of steps and tokens are fitted, and the critical batch size is computed from the 20%-overhead condition; the fits of $B^\star$ against $N$ and $D$ are power laws (Section 3.2, Appendix Tables 6 and 7). The controlled comparisons train larger models to the target loss of a smaller one at a fixed data size (Section 3.3), and vary the target loss at a fixed model size to under- and over-train.

## Remarks

- The measurement trains with a constant learning rate and exponential weight averaging rather than a decay schedule; the source benchmarks this against the schedule-free optimizer, cosine and WSD schedules around the optimal step counts of the constant+EWA runs (Section 2.2).
- The exponent $0.47$ in the tokens is close to the exponent of [[bergsma2025power]]'s fit of Zhang et al.'s law on its own scale ($0.462$ against $0.47$; Bergsma et al. convert the coefficient by a factor of 5 and divide by the tokens per sequence), which that paper's authors read as evidence that the relation of the critical batch size to the data size persists across the differences of the two setups (Section 3.3, Appendix D.3).
- The source notes that it is unclear how the context length would affect the efficiency of training or whether the scaling of CBS varies with it (Section 2.3); its ablations find the relative optimization efficiency across batch sizes very similar at the four context lengths 512, 1024, 2048 and 4096 (Figure 4).