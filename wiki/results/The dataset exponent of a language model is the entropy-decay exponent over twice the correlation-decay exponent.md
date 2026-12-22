---
type: result
summary: "If a language model can use a context only once its correlations show in the training text, its excess loss falls as a power of the number of tokens whose exponent follows from two power laws of the text."
rigor: heuristic
provenance: published
source: "[[cagnetta2026deriving]]"
locator: "Section 3, Eq. (8); Appendix A, Eq. (40)"
assumes: ["[[Power-law decay of the conditional entropies and of the pair correlations of tokens]]", "[[Cross-entropy of the next token]]", "[[A model uses a context length once its strongest pair correlation exceeds the sampling noise, and then learns it fast]]", "[[Context window much longer than the horizon that the data allow]]"]
uses: ["[[Power-law scaling of the test loss]]", "[[Conditional entropy]]"]
shows: ["[[Neural scaling laws]]"]
explains: ["[[Neural scaling laws]]"]
quantity: ["[[Excess risk]]"]
architectures: ["[[Transformers]]"]
independent-of: [initialization, algorithm]
about: ["[[Predicting scaling exponents from data]]"]
review: draft
---

Let a text have the entropy-decay exponent $\gamma$ and the correlation-decay exponent $\beta$ of [[Power-law decay of the conditional entropies and of the pair correlations of tokens]]. A language model trained on $n$ tokens has the test loss

$$R(n) - \mathrm{H}_\infty \asymp n^{-\gamma/(2\beta)} .$$

Without the assumption of fast learning, the exponent is $\min\{\delta, \gamma/(2\beta)\}$, where $\delta$ is the exponent with which the excess loss within the horizon falls.

Let $R_k$ be the test loss of the prediction of a token from exactly the $k$ tokens before it. If the gain from a token follows the same curve at every distance once the data are measured in units of its threshold, then for large $k$

$$R_k(n) - \mathrm{H}_\infty \asymp k^{-\gamma}\, g\!\left(n / k^{2\beta}\right)$$

with one function $g$ for all $k$.

```quote
Intriguingly, in the within time horizon the fast learning regime $\delta>\frac{\gamma}{2\beta}$ (in which information within the prediction time horizon is quickly learned well before the time horizon extends as $P$ increases), the decay exponent is simply $\frac{\gamma}{2\beta}$ which only depends on two statistical properties of natural language itself, namely the decay of $n$-gram entropy with $n$, governed by $\gamma$, and the decay of correlations with $n$ governed by $\beta$.
```

```figure
id: language-statistics-dataset-exponent
title: The two parts of the excess loss of a language model against the number of training tokens *n*
about: The two terms of the derivation in Appendix A of the source, with all prefactors set to one, which the theory does not predict. The first is the loss from not using tokens beyond the horizon, n^(−γ/(2β)). The second is the loss from an imperfect use of the tokens within the horizon, the integral of s^(2βδ − γ − 1) from 1 to the horizon n^(1/(2β)), times n^(−δ). It takes the slope of the first term when δ is larger than γ/(2β), and the slope −δ when it is smaller. The sliders start at the exponents that the source measures on TinyStories, γ = 0.325 and β = 0.88. Drawn for n from 1 to 10 billion.
x: number of training tokens *n* | 1 .. 10000000000 | log
y: excess loss, relative | 0.001 .. 10 | log
control: g | entropy-decay exponent *γ* | 0.1 .. 0.6 step 0.005 | 0.325
control: b | correlation-decay exponent *β* | 0.3 .. 1.5 step 0.01 | 0.88
control: c | exponent within the horizon *δ* | 0.05 .. 1 step 0.05 | 0.5
let: k = 2*b*c - g
series: beyond the horizon | x^(-g/(2*b))
series: within the horizon | if(abs(k) < 0.000001, ln(x)/(2*b), (x^(k/(2*b)) - 1)/k) * x^(-c)
```

> [!notation]
> - $\mathrm{H}_k$ — the conditional entropy of the next token given the $k$ tokens before it.
> - $g$ — a function of one variable, the same for all context lengths.

## Derivation

In the source. A correlation of strength $k^{-\beta}$ stands out from counting noise of order $n^{-1/2}$ when $n \gtrsim k^{2\beta}$, so the horizon is $k^\star(n) \asymp n^{1/(2\beta)}$. The model cannot do better than the entropy at its horizon, and $\mathrm{H}_{k^\star} - \mathrm{H}_\infty \asymp (k^\star)^{-\gamma} = n^{-\gamma/(2\beta)}$. The excess losses at shorter distances add up to $n^{-\delta}$ if $\delta$ is smaller than this exponent, and to the same power $n^{-\gamma/(2\beta)}$ if it is larger.

## Remarks

- The law is in the amount of data for a model trained to its best loss. It says nothing about the course of training.
- The step from "the correlation shows in the data" to "the model uses it" is an assumption about training, and the source says that it depends on the architecture.
- [[The dataset exponents of small transformers on TinyStories and WikiText match the prediction from text statistics]] is the test.
- [[The loss of a growing softmax falls as the inverse cube root of training time]] gives an exponent of $1/3$ in training time that does not depend on the data. Its source carries the exponent over to the amount of data for runs that use each example once. The law here is for models that are trained to their best loss on a fixed set of tokens.
