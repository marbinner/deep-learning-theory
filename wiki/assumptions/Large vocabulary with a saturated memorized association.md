---
type: assumption
summary: The vocabulary and the scale of the memorized answer tend to infinity together, the latter faster than the logarithm of the former, at a fixed context, a fixed number of common tokens and a bounded output of the induction head.
axis: [regime, data]
source: "[[musat2026invariant]]"
locator: "Appendix D.4, (A3) and (A4)"
review: draft
---

The number $N_{\mathrm v}$ of tokens in the vocabulary tends to infinity because more rare tokens are added, and the scale $\delta$ of the logits from the memorized association tends to infinity with $N_{\mathrm v}\,\mathrm{e}^{-\delta}\to0$. The length of the context, the number of common tokens and the scale of the output of the induction head are fixed. For a common query, its usual partner does not occur in any other pair of the context.

```quote
We work in the saturated-IWL, large-vocabulary regime: the sequence length [...] are all held fixed, while [...] (the rare vocabulary grows) and the IWL scale $\delta\to\infty$ jointly
```

> [!notation]
> - $N_{\mathrm v}$ — the number of tokens in the vocabulary.
> - $\delta$ — the scale of the logits that the memorized association gives.
