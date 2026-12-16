---
type: definition
kind: procedure
summary: A stochastic decoding method that samples the next token from the smallest set of tokens whose probability mass reaches a threshold, renormalized over that set.
axis: algorithm
source: "[[holtzman2020curious]]"
locator: "Section 3.1, Equations (2) and (3)"
review: draft
---

**Nucleus sampling** is a stochastic decoding procedure for a [[Softmax language model|language model]] over a vocabulary $\mathcal{A}$. Given a context $c$, let $\mathbb{P}(v \mid c)$ be the model's probability for token $v \in \mathcal{A}$. For a threshold $\rho \in (0,1]$, the top-$\rho$ vocabulary $\mathcal{A}^{(\rho)}$ is the smallest subset of $\mathcal{A}$ whose total probability is at least $\rho$:

$$\sum_{v \in \mathcal{A}^{(\rho)}} \mathbb{P}(v \mid c) \ge \rho.$$

Let $q = \sum_{v \in \mathcal{A}^{(\rho)}} \mathbb{P}(v \mid c)$. The next token is sampled from the renormalized distribution

$$\mathbb{P}^{(\rho)}(v \mid c) = \begin{cases} \mathbb{P}(v \mid c) / q, & v \in \mathcal{A}^{(\rho)}, \\ 0, & \text{otherwise}. \end{cases}$$

```quote
We propose a new stochastic decoding method: Nucleus Sampling. The key idea is to use the shape of the probability distribution to determine the set of tokens to be sampled from.
Given a distribution $P(x|x_{1:i-1})$, we define its top-$p$ vocabulary $V^{(p)}\subset V$ as the smallest set such that

$$\sum_{x\in V^{(p)}}P(x|x_{1:i-1})\geq p.$$

(2)

Let $p^{\prime}=\sum_{x\in V^{(p)}}P(x|x_{1:i-1})$.
The original distribution is re-scaled to a new distribution, from which the next word is sampled:

$$P^{\prime}(x|x_{1:i-1})=\left\{\begin{array}[]{ll}P(x|x_{1:i-1})/p^{\prime}&\mbox{if }x\in V^{(p)}\\
0&\mbox{otherwise.}\end{array}\right.$$
```

> [!notation]
> - $\mathcal{A}$ — the vocabulary: the finite set of tokens the model can produce.
> - $c$ — the context: the tokens already generated or the input passage.
> - $v$ — a token of the vocabulary.
> - $\rho$ — the cumulative probability threshold of top-$\rho$ truncation; the source writes `p`.
> - $q$ — the total probability mass of the top-$\rho$ vocabulary, over which the truncated distribution is renormalized; the source writes `p'`.

## Remarks

The source writes the context as $x_{1:i-1}$ and a token as $x$; this note writes $c$ and $v$ to avoid the wiki's $x$ for an input vector. The source writes the threshold as `p` and the renormalizing mass as `p^{\prime}`; this note writes $\rho$ and $q$ because $p$ is the wiki's number of trainable parameters. The size of the sampled set changes at every step according to the shape of the predicted distribution (Section 3.1).
