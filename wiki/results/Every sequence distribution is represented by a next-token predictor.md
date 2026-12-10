---
type: result
summary: Every distribution over token sequences is represented exactly by a next-token predictor, by the chain rule of probability, so what the objective can represent is not its restriction.
rigor: proved
kind: proposition
provenance: published
source: "[[bachmann2024pitfalls]]"
locator: "Fact 1, Section 3"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Next-token prediction]]"]
review: draft
---

Let $\mathcal{D}$ be any distribution over pairs $(u, r)$ of a prefix $u$ and a response $r = (r_1, \dots, r_T)$ of tokens from a finite vocabulary. Then there is a next-token predictor with parameters $\theta$ whose probability $\mathbb{P}(r_t \mid u, r_{<t}; \theta)$ equals the probability that $\mathcal{D}$ gives to the token $r_t$ after the prefix $u$ and the response tokens $r_{<t}$, for every $t$, every prefix and every response. Sampling from the predictor one token at a time therefore reproduces $\mathcal{D}$ exactly, so every distribution over token sequences is represented by a next-token predictor.

```quote
By the chain rule of probability we have ${\mathbb{P}}_{\mathcal{D}}(\bm{r}\;|\;\bm{p})=\prod_{i=1}^{L_{\texttt{resp}}}{\mathbb{P}}_{\mathcal{D}}(r_{i}\;|\;\bm{p},\bm{r}_{<i})$. Therefore, define a next-token predictor LM such that for every valid value of $i,\bm{p}$, and $\bm{r}$, we have $\texttt{LM}(\hat{r}_{i}=r_{i}\;;\bm{p},\bm{r}_{<i})\coloneq{\mathbb{P}}_{\mathcal{D}}(r_{i}|\bm{p},\bm{r}{<i})$. Then, sampling $\bm{r}\sim\mathcal{D}|\bm{p}$, is equivalent to autoregressively sampling $\bm{r}\stackrel{{\scriptstyle\mathclap{\mbox{{\tiny\tt ag}}}}}{{\sim}}\texttt{LM}(\cdot\;;\bm{p})$.
```

> [!notation]
> - $u$ — the prefix of a sequence: the tokens the model reads before it predicts the response.
> - $r$ — the response: the tokens the model is trained to predict, $r = (r_1, \dots, r_T)$, with $r_{<t}$ its first $t-1$ tokens.
> - $T$ — the number of tokens in the response.

## Proof

In the source, as Fact 1, by the chain rule of probability. The distribution factors as

$$\mathbb{P}_{\mathcal{D}}(r \mid u) = \prod_{t \in [T]} \mathbb{P}_{\mathcal{D}}(r_t \mid u, r_{<t}),$$

and a predictor whose conditional equals the distribution's conditional for every prefix has the same factorization, so sampling from it reproduces the distribution. No assumption is made on the predictor beyond its having one conditional for each prefix and token.

## Remarks

- The source calls it Fact 1, and states it as the defence that the objective can represent any distribution, including one over plans or over solutions to a problem.
- The fact is about representation, not about learning: it says that a predictor with these conditionals exists, not that training finds it, that it is found from finitely many samples, or that it is found in time that grows slowly with the length of the response.
- The prefix and the response are of fixed length in the source's statement, for simplicity; nothing in the argument uses that, and the same construction applies token by token to sequences of any length.
