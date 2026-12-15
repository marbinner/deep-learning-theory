---
type: assumption
summary: "In the extreme-value abstraction of long-context retrieval, the N effective distractors have independent attention logits drawn from a common Gaussian, and their number grows without bound."
axis: [data, regime]
uses: ["[[Scaled dot-product attention]]"]
source: "[[ghaffari2026context]]"
locator: "Theorem 1, Eqs. (5)-(6)"
review: draft
---

The distractors of one retrieval step have independent attention logits. For each context length $N$, the context contains one decisive item with attention logit $\mathrm{S}_{\star}\leq\gamma$ almost surely and $N$ effective distractors whose logits $Z_{1},\ldots,Z_{N}$ are independent and identically distributed as $\mathcal{N}(0,\sigma^{2})$. The decisive item's attention mass is the softmax mass

$$\alpha_{\star,N}=\frac{\exp(\mathrm{S}_{\star}/\tau)}{\exp(\mathrm{S}_{\star}/\tau)+\sum_{i=1}^{N}\exp(Z_{i}/\tau)},$$

at temperature $\tau>0$, and the decoder is $\rho$-faithful: it answers correctly with probability at most $a_{0}$ when this mass is below $\rho\in(0,1)$. The number of effective distractors $N$ grows without bound; the statement is about the limit $N\to\infty$ and the finite-$N$ bound that precedes it.

```quote
For each context length $N$, let the context contain one decisive item with attention logit $S_{\star}\leq\gamma$ almost surely and $N$ effective distractors with independent logits [...] be the relevant attention mass, and assume the decoder is $\rho$-faithful.
```

> [!notation]
> - $Z_{i}$ — the attention logit of the $i$-th effective distractor, an independent Gaussian.
> - $N$ — the number of effective distractors.
> - $\mathrm{S}_{\star}$ — the attention logit of the decisive item, almost surely at most $\gamma$.
> - $\gamma$ — the almost-sure upper bound on the decisive item's attention logit, the signal margin.
> - $\tau$ — the temperature of the attention softmax.
> - $\rho$ — the attention-mass threshold above which the decoder uses the evidence.
> - $a_{0}$ — the base accuracy: the accuracy when the decisive evidence's mass is below $\rho$.
> - $\alpha_{\star,N}$ — the attention mass the decisive item receives at temperature $\tau$ against the $N$ distractors.

## Remarks

- The Gaussianity and independence are assumptions of the abstraction, not measurements: the source's own diagnostics reject Gaussianity of real attention logits at every context length tested and independence at $N=100$ (Appendix D), and it treats the theorem as a diagnostic baseline rather than a calibrated quantitative bound.
- The source writes the distractor logits `Z_{i}` and the decisive logit `S_{\star}`; this note writes the decisive logit upright, `\mathrm{S}_{\star}`, because the wiki gives the italic `S` to the sample size.