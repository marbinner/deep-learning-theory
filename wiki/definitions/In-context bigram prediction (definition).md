---
type: definition
kind: property
summary: "A model performs in-context bigram prediction when its next-token probabilities are the posterior transition probabilities estimated from the transition counts in the prefix."
source: "[[edelman2024evolution]]"
locator: "Section 2.2, Eq. (3)"
review: draft
---

A model performs **in-context bigram prediction** on [[Markov chain sequence data (definition)|Markov chain sequence data]] when, at each position, its probability for the next token $j$ is the posterior mean of the transition probability from the current token to $j$ under the uniform Dirichlet prior:

$$\hat P_j = \frac{c_j+1}{N+k},$$

where $c_j$ is the number of previous positions $i'$ at which the token is $j$ and the token before it is the current token, and $N = \sum_{j=1}^{k} c_j$ is the total number of such transitions in the prefix.

```quote
As such, our best (point) estimate for each state $j$ is given by:

$$\mathbb{E}\left[\mathcal{P}_{ij}|\bm{x}\right]=\frac{c_{ij}+\alpha_{j}}{N+\sum_{i}\alpha_{i}}.$$

(3)

For the uniform Dirichlet, $\bm{\alpha}=(1,\ldots,1)^{\top}$, it is $\mathbb{E}\left[\mathcal{P}_{ij}|\bm{x}\right]=\frac{c_{ij}+1}{N_{i}+k}$.
```

> [!notation]
> - $\hat P_j$ — the estimated probability that the next token is $j$, given the current token and the prefix.
> - $c_j$ — the number of positions in the prefix at which the current token was followed by token $j$.
> - $N$ — the number of observed transitions from the current token in the prefix.

## Remarks

- The source calls this the bigram strategy. It is the Bayes-optimal predictor when the transition matrix is drawn from the uniform Dirichlet prior, up to the difference in the initial state noted in the source's Remark 2.1.
- Eq. (3) of the source prints the denominator as `N+\sum_i \alpha_i`; the uniform case that follows it on the same page gives $N_i+k$, where $N_i$ is the number of transitions observed from state $i$. This note writes that denominator, with $N$ for $N_i$, and uses $c_j$ for the count $c_{ij}$ at the current token $i$.
- The source compares this strategy with a unigram strategy, which treats the tokens as independent draws and estimates the stationary distribution from their frequencies (Section 2.2). The two strategies are the baselines against which the trained models are measured.