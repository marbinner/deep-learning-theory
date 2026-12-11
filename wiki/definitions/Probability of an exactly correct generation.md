---
type: definition
kind: quantity
summary: The probability that a model, sampling one token at a time from its own conditionals, produces a given response exactly.
source: "[[bachmann2024pitfalls]]"
locator: "Eq. (1), Section 2"
review: draft
---

The **probability of an exactly correct generation** is the probability that a model which samples one token at a time from its own conditional distribution produces a given response exactly. With $u$ the prefix, $r = (r_1, \dots, r_T)$ the response, and $\mathbb{P}(\hat r_t = r_t \mid u, r_{<t}; \theta)$ the probability that the model gives to the token $r_t$ after the prefix and the response's earlier tokens, the probability is

$$\mathbb{P}(\hat r = r \mid u; \theta) = \prod_{t \in [T]} \mathbb{P}\bigl( \hat r_t = r_t \mid u, r_{<t}; \theta \bigr),$$

as in Eq. (1); on the event that the generation matches, the generated prefix equals $r_{<t}$, so this is also the probability of the exact match under autoregressive sampling. It is one when the model gives probability one to every token of the response, and zero when it gives probability zero to any one of them.

```quote
Consider a next-token-predicting language model $\texttt{LM}_{\theta}$ (with parameters $\theta$) such that ${\texttt{LM}}_{\theta}(\hat{s}_{i}=s_{i};\bm{s}_{<i})$ is the probability that the model assigns to the $i$th output $\hat{s}_{i}$ taking the value $s_{i}$, given as input the sequence $\bm{s}_{<i}$. Note that the next-token predictor only defines the probability for a single future token given an input, but not the joint probability of multiple future tokens. This joint probability is axiomatically defined analagous to the chain rule of probability: [...] where $\hat{\bm{r}}=\bm{r}$ denotes an exact token-by-token match.
```

> [!notation]
> - $u$ — the prefix: the tokens the model reads before it generates the response.
> - $r$ — the response: the tokens that the generation is compared with, $r = (r_1, \dots, r_T)$.
> - $T$ — the horizon: the number of steps of a generation, or the number of tokens of a response.
> - $\hat r$ — the generated response: the tokens the model samples one at a time.

## Remarks

- The source writes the prefix as `p`, the response as `r`, the generated response as `\hat{r}` and the model as `LM_θ`; this note writes the prefix $u$.
- The probability is that of the model, not of the data. The data has a probability for the same response, and the two differ by the model's error; the quantity here is the one that a generation procedure attains.
- The definition is of the joint probability under the model's factorization and says nothing about a particular decoding rule; a statement about what a decoder produces needs that rule named.
