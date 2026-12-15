---
type: assumption
summary: "In the extreme-value abstraction of long-context retrieval, the decisive item competes under softmax attention at temperature tau, with attention mass the ratio of its exponential logit to the sum over itself and the distractors."
axis: algorithm
uses: ["[[Scaled dot-product attention]]"]
source: "[[ghaffari2026context]]"
locator: "Theorem 1, Eq. (6)"
review: draft
---

The decisive item competes under softmax attention at a fixed temperature $\tau>0$. Its attention mass against the $N$ effective distractors is

$$\alpha_{\star,N}=\frac{\exp(\mathrm{S}_{\star}/\tau)}{\exp(\mathrm{S}_{\star}/\tau)+\sum_{i=1}^{N}\exp(Z_{i}/\tau)},$$

where $\mathrm{S}_{\star}$ is the decisive item's attention logit and $Z_{1},\ldots,Z_{N}$ the distractors' logits. The decoder is $\rho$-faithful: it answers correctly with probability at most $a_{0}$ when this mass is below $\rho\in(0,1)$.

```quote
Consider a model with attention mass $\alpha_{\star,N}$ assigned to the decisive evidence. For a threshold $\rho\in(0,1)$ and base accuracy $a_{0}\in[0,1]$, the decoder is $\rho$-faithful if [...] Here $a_{0}$ may be the chance accuracy of a multiple-choice task, the accuracy of a prior-only model, or the accuracy of an abstaining verifier.
```

> [!notation]
> - $\alpha_{\star,N}$ — the attention mass the decisive item receives at temperature $\tau$ against the $N$ distractors.
> - $\mathrm{S}_{\star}$ — the attention logit of the decisive item.
> - $Z_{i}$ — the attention logit of the $i$-th effective distractor.
> - $N$ — the number of effective distractors.
> - $\tau$ — the temperature of the attention softmax.
> - $\rho$ — the attention-mass threshold above which the decoder uses the evidence.
> - $a_{0}$ — the base accuracy: the accuracy when the decisive evidence's mass is below $\rho$.

## Remarks

- The softmax is the mechanism of [[Scaled dot-product attention]]; the abstraction keeps one retrieval bottleneck and no multi-layer or multi-head computation (Section "A theorem for attention-mediated poisoning").