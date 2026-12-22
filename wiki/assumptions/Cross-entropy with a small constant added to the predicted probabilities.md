---
type: assumption
axis: objective
summary: The loss is the cross-entropy between the true next-token distribution and the model's probabilities, with a small positive constant added inside the logarithm so that it stays finite.
source: "[[nichani2024transformers]]"
locator: "Section 3.3, Eq. (18); the constant in Appendix D.2"
review: draft
---

The model outputs a probability $f_{s}$ for every symbol $s$, and the true probability of $s$ as the next token is $P_{z_T s}$. The training objective is the expectation over sequences of

$$-\sum_{s}P_{z_T s}\,\log\left(f_{s}+\varepsilon\right),$$

with a small constant $\varepsilon>0$.

```quote
However, if the token $s^{\prime}$ does not appear in $s_{1:T}$, then $f_{\theta}(s_{1:T})_{s^{\prime}}$ is $0$ and the cross entropy loss is infinite. As such, we perturb the predictions by some small $\epsilon>0$.
```

> [!notation]
> - $\varepsilon$ — the constant added to the predicted probabilities.
> - $P_{z_T s}$ — the true probability that the symbol $s$ follows the last token $z_T$.
> - $s$ — a symbol of the alphabet.
> - $z_T$ — the last token of the input.
> - $T$ — the length of the input sequence.

## Remarks

- In the proof of the source $\varepsilon=T_{\mathrm{eff}}^{-1/2}$, with $T_{\mathrm{eff}}$ the [[Effective sequence length far above the alphabet size|effective sequence length]].
- The model here copies symbols from the context, so its probabilities are not the softmax of trained scores, as they are in the [[Cross-entropy of the next token|usual next-token loss]].
