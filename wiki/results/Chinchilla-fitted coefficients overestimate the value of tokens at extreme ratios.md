---
type: result
summary: Fitting the Chinchilla loss law only on runs of at most 100 tokens per parameter overestimates the loss improvement from additional data at extreme ratios; fits that include them give flatter curves.
rigor: empirical
provenance: published
source: "[[sardana2024beyond]]"
locator: "Section 5, Table 1"
assumes: ["[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[The loss follows the three-term Chinchilla form]]"]
uses: ["[[Token multiplier]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Overtraining small models]]"]
review: draft
---

For transformer language models of the MPT architecture trained on a single epoch over general web text and code, fitting the three-term Chinchilla loss law to runs of at most 100 tokens per parameter overestimates the improvement in loss from additional tokens as the token multiplier grows: fits on successively larger subsets of the source's own runs — no more than 100, then 250, then 500 tokens per parameter, then all the runs — give successively flatter scaling curves (Table 1), and none of the fitted parametric curves fits the 150-million-parameter long-ratio training results well; the source adds that the form is not flexible enough to accurately model the behaviour of both the smaller (at most 150-million-parameter) and the larger models at those durations. The source reads this as saying that although models keep learning at extreme training durations, they do so more slowly than the Chinchilla-law extrapolation predicts.

```quote
First, we see that our parameteric curves follow a consistent trend—as we use more extreme data in our fitting procedure, our scaling curves become flatter. This trend suggests that if we only use data from typical token ratios to determine our scaling law coefficients, we will overestimate the impact of additional training data as we move towards the long-data-ratio regime. Taken together with our results from Sec. 4, our experiments show that although models continue to learn at extreme training durations, they do so more slowly than scaling laws predict.
```

## Method

The Chinchilla law is refitted to successively larger subsets of the source's 47 runs: first the runs with no more than 100 tokens per parameter, then no more than 250, then no more than 500, and then all the runs (Table 1). Each fit follows the parametric fitting procedure of the Chinchilla paper's Appendix D.2 — minimizing a Huber loss of the log-sum-exp form with the smoothing constant $\delta_{\mathrm{huber}} = 10^{-3}$ by L-BFGS from a grid of starting points — and the coefficients of every fit are tabulated (Table 1). The 150-million-parameter runs at the extreme ratios are fitted by none of the subsets' curves.

> [!notation]
> - $\delta_{\mathrm{huber}}$ — the smoothing constant of the Huber loss used in the fit; the source writes `\delta`.

## Remarks

- The source's fitted exponents drift with the range of the fit: including the extreme runs flattens the curves, so the exponents the Chinchilla paper fitted near compute-optimality are not the exponents that govern the loss at extreme ratios (Section 5, Table 1).
- The source says the failure to fit the 150M long-ratio runs is "somewhat surprising" and that the parametric form is not flexible enough at those durations, calling for further research into the limits of scaling-law extrapolation (Section 5).
- The source notes that its own coefficients differ from the Chinchilla paper's, as expected since the data and architectures differ, and cites a replication study finding that the rounded coefficients of that paper bias its predictions (Section 5).
- This result bounds how far the calculation of [[Inference cost moves the compute-optimal allocation to smaller models trained longer]] can be trusted at extreme multipliers: with coefficients fitted near compute-optimality, that calculation overstates the quality an extreme multiplier buys.
- The source writes the loss as `L` and its fitting constants as `A`, `B`, `E`, `\alpha` and `\beta`; the loss law is [[The loss follows the three-term Chinchilla form]], whose note gives the translation, and the smoothing constant of the fit is written $\delta_{\mathrm{huber}}$ here, because `\delta` names a perturbation elsewhere in the wiki.