---
type: result
summary: "Measuring the critical batch size directly by branched training from checkpoints of OLMo 1B and 7B, it starts near zero, grows rapidly and plateaus, and the gradient noise scale underestimates it."
rigor: empirical
provenance: published
source: "[[merrill2025critical]]"
locator: "Section 3.1, Section 3.3 and Figure 2"
quantity: ["[[Critical batch size (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Adam]]", "[[Dolma]]"]
unreported: [target, objective, initialization]
about: ["[[Critical batch size]]"]
review: draft
---

Measuring the [[Critical batch size (definition)|critical batch size]] directly, without a proxy, by branched training from checkpoints of OLMo 1B and 7B pre-training, the source finds that it starts near $0$ at initialization, grows rapidly within the first $50$k tokens, and then plateaus around $4096$ documents of $4096$ tokens each, with a qualitatively similar curve at both model sizes. The [[Gradient noise scale|gradient noise scale]] of [[mccandlish2018empirical]], computed with its estimator at the same checkpoints, underestimates the measured critical batch size by several orders of magnitude on both models, and its qualitative trend does not match the measured one, especially for OLMo 7B, whose mismatch is sharper than for OLMo 1B, whose qualitative pattern is more similar.

```quote
Figure 2 shows the CBS $B^{*}$ measured via Section 3.1 across training checkpoints for OLMo 1B and 7B. The CBS increases over training in a similar way for both model sizes: the CBS starts near 0, grows rapidly within the first 50k tokens, and then plateaus around 4096. [...] Figure 3 shows that, for both OLMo 1B and 7B, the gradient noise scale underestimates the CBS by several orders of magnitude. Furthermore, especially for OLMo 7B, the qualitative trend does not match the CBS. [...] we conclude that, in general, the noise scale cannot be used reliably as a proxy for the CBS.
```

> [!notation]
> - $B^{\star}$ — the critical batch size measured at a checkpoint: the largest batch size whose branch recovers the loss of the small-batch run within the window $\Delta$, as in the `source` paper's Section 3.1.
> - $\Delta$ — the token budget of one branched training run, set to 2B tokens; the window in which a changed batch size has to recover its loss.
> - $\varepsilon$ — the loss tolerance of the measurement, set to 0.01: a branch whose loss recovers to within it of the small-batch loss counts as undegraded.

## Method

From a checkpoint of an OLMo 1B or 7B pre-training run, the source trains branches at several batch sizes for a fixed token budget $\Delta = 2$B tokens, and takes as the critical batch size the largest batch size whose loss recovers to within a tolerance $\varepsilon = 0.01$ of the loss of the small-batch branch (Section 3.1). The measurement is repeated at checkpoints across training; the plotted point is the geometric mean of the lower bound $B^{\star}$ and the least multiplier $k > k^{\star}$ that degrades the loss (Section 3.2). The gradient noise scale is computed at the same checkpoints with the estimator of [[mccandlish2018empirical]] (Appendix B of the source).

## Remarks

- The measurement assumes that if a branch recovers in loss within $\Delta$ tokens its loss keeps matching the small-batch loss afterwards (the local recovery assumption, Section 3.1 of the source); the tolerance and the window are set heuristically.
- The experiments are on two open-weight models of one family (OLMo 1B and 7B) with one pretraining corpus, and the critical batch size is measured in documents of 4096 tokens; the source leaves open how sensitive the measurement is to the window $\Delta$ and whether different values of $\Delta$ bias it (Section 5).
- The critique of the gradient noise scale is empirical: the source shows the proxy and the measurement disagree on these models, and does not prove the proxy wrong in general (Section 2 lists the assumptions it finds strong: SGD rather than Adam, and a well-conditioned Hessian).
- [[The critical batch size is predicted by the gradient noise scale]] reports the agreement on the tasks of [[mccandlish2018empirical]] at the order-of-magnitude level; the two statements measure different quantities on different model families, and this one is evidence against the proxy at the scale of OLMo.