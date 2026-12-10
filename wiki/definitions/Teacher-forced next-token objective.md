---
type: definition
kind: object
summary: The objective that maximizes the expected log-probability of each response token given the prefix and the ground-truth tokens before it.
axis: objective
source: "[[bachmann2024pitfalls]]"
locator: "Definition 2, Section 2"
review: draft
---

A **teacher-forced next-token objective** is the objective of a next-token predictor trained on pairs $(u, r)$ of a prefix $u$ and a response $r = (r_1, \dots, r_T)$. The model with parameters $\theta$ gives the probability $\mathbb{P}(r_t \mid u, r_{<t}; \theta)$ to the $t$-th token of the response, given the prefix and the ground-truth response tokens before it, and the objective is the expected sum of their logarithms,

$$J(\theta) = \mathbb{E}_{(u, r) \sim \mathcal{D}} \left[ \sum_{t \in [T]} \log \mathbb{P}(r_t \mid u, r_{<t}; \theta) \right],$$

which training maximizes. The objective is teacher-forced because the model reads the ground-truth tokens $r_{<t}$ rather than its own predictions: at inference the same model is instead fed the tokens it has itself emitted, one at a time.

```quote
Teacher-forced training is a form of training-time next-token prediction in that we find parameters $\theta$ that maximize the next-token log-probability sum [...] The key property of the objective is that we extract the model’s output, allowing the model access to the ground truth response preceding the current token.
```

> [!notation]
> - $u$ — the prefix of a sequence: the tokens the model reads before it predicts the response.
> - $r$ — the response: the tokens the model is trained to predict, $r = (r_1, \dots, r_T)$, with $r_{<t}$ its first $t-1$ tokens.
> - $T$ — the number of tokens in the response.
> - $J(\theta)$ — the teacher-forced objective, as a function of the parameters.

## Remarks

- The source writes the objective as `J_next-token`, the response length as `L_resp`, and the model as `LM_θ`; this note writes them $J$, $T$ and $\mathbb{P}(\cdot \mid \cdot; \theta)$.
- The expectation is over the distribution of prefix-response pairs, so the objective is the population version. Its sample version averages over a corpus of such pairs, which is what pretraining on text does.
- The source separates the training objective from autoregressive inference, in which the model reads its own output. The two are often both called next-token prediction, and the failures of each are different.
