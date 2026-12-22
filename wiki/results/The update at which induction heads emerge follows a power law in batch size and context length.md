---
type: result
summary: Across 35 language models of 50 million to 6.9 billion parameters, the update at which induction heads emerge falls as the batch size to the power 0.37 and the context length to the power 0.62, and model size adds nothing significant.
rigor: empirical
provenance: published
source: "[[aoyama2026predicting]]"
locator: "Sections 5.2, 6.1 and 6.2, Equations 6 and 7, Appendices C, D and J"
assumes: ["[[GPT-2 and Pythia models trained with varied batch size and context length]]", "[[Natural text input to a language model]]", "[[Causal language modeling on natural text]]", "[[Next-token prediction on a text corpus]]"]
unreported: [initialization]
quantity: "[[Emergence point of induction heads]]"
shows: "[[Induction heads]]"
architectures: ["[[Transformers]]"]
about: ["[[Birth of an induction head]]", "[[Induction heads]]"]
review: draft
---

In [[GPT-2 and Pythia models trained with varied batch size and context length|35 language models]] with batches of $N_{\mathrm B}$ sequences of $T$ tokens, the number $\tau_{\mathrm{up}}$ of updates at the [[Emergence point of induction heads|emergence point of induction heads]] is fitted by

$$\tau_{\mathrm{up}}\approx\mathrm{e}^{13.26}\,N_{\mathrm B}^{-0.37}\,T^{-0.62}.$$

Counted in training tokens, $\tau_{\mathrm{up}}N_{\mathrm B}T$, the emergence is at about $\mathrm{e}^{13.26}N_{\mathrm B}^{0.63}T^{0.38}$. So larger batches and longer contexts bring the heads after fewer updates but after more tokens. The correlation between predicted and observed numbers of tokens is 0.986. The number of parameters of the model is not a significant predictor.

```quote
Following Kaplan et al. (2020), we estimate the parameters $\alpha$, $\beta$, and $\gamma$ using a simple ordinary least squares regression in log space and obtain $\alpha=13.26$, $\beta=-0.37$, and $\gamma=-0.62$ [...] We find a strong correlation of $r=.986$ ($p<.001)$.
```

```figure
id: induction-head-emergence-law
title: The update at which induction heads emerge
about: The curve is the power law that the source fits to 35 language models, with its three fitted constants, for the batch size set by the control. The grey curve is the same law for a batch of 16 sequences, the size at which the source varies the context length of its smallest model. No data points are drawn.
x: context length *T*, in tokens | 32 .. 2048 | log
y: updates at the emergence point | 100 .. 100000 | log
control: s | batch size | 4 .. 1024 step 4 | 128
series: batch size set by the control | exp(13.26) * s^(-0.37) * x^(-0.62)
series: batch size 16 | exp(13.26) * 16^(-0.37) * x^(-0.62) | grey
```

> [!notation]
> - $T$ — the number of tokens of a sequence.
> - $N_{\mathrm B}$ — the number of sequences in a batch.
> - $\tau_{\mathrm{up}}$ — the number of updates at the emergence point of induction heads.

## Method

Sections 3 and 6, Appendix C. The emergence point is found for each model from a fit to the best prefix-matching score. The three constants come from ordinary least squares on logarithms. In a fit with model size as a third predictor, its coefficient is not significant for this score. In five-fold cross-validation, fits on 28 models predict the other seven with $R^2$ mostly between 0.8 and 0.9 across the four scores that the source tries. Six settings are repeated with two further seeds, and the fits for the three seeds agree with each other.

## Remarks

- **It is a fit, not a derivation.** The source gives no reason for the exponents. The learning rate and the corpus are the same in all the authors' runs, so the constant $13.26$ may depend on them.
- **How firm the exponents are.** They depend on which runs and which score are fitted. The fit to the six repeated settings alone gives a power of 0.47 for the batch size and 0.59 for the context length (Table 6). Fits to other measures of induction give powers between 0.38 and 0.59 for the batch size and between 0.47 and 0.80 for the context length (Table 4).
- **Range.** The models differ in size by a factor of about 140 and in tokens per update by a factor of about 4000. The source's words for these ranges, more than three and five orders of magnitude, overstate them.
- **Where it may end.** In runs with batches of 128 the source sees signs that a very long context delays the emergence again. It writes that the law "may primarily describe the pre-saturation regime", and leaves the question open (Appendix J).
- **Statistics of the data move the slope, not the start.** With the batch size and context length fixed, the source varies the share of training sequences that contain a repeated pair. This changes how fast the score rises after the emergence point (rank correlation 0.93) and not significantly the point itself (rank correlation $-0.64$) (Section 5.2). When only 30% of the sequences contain one, no head emerges (Figure 2). A context of 16 tokens or less gives no induction heads at all.
- A longer context has the opposite effect in a minimal model, where it only adds pairs that do not help: [[The formation time of an induction head grows as the square of the number of context pairs]].
