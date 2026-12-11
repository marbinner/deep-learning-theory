---
type: definition
kind: property
summary: "A model performs in-context empirical bigram prediction when its next-token probabilities are the empirical frequencies of transitions from the current token in the prefix."
source: "[[edelman2024evolution]]"
locator: "Section 2.3, proof of Proposition 2.2"
review: draft
---

A model performs **in-context empirical bigram prediction** on [[Markov chain sequence data (definition)|Markov chain sequence data]] when, at each position, its probability for the next token $j$ is the empirical frequency of transitions to $j$ from the current token in the prefix:

$$\tilde P_j = \frac{c_j}{N},$$

where $c_j$ is the number of previous positions $i'$ at which the token is $j$ and the token before it is the current token, and $N = \sum_{j=1}^{k} c_j$ is the total number of such transitions in the prefix, with $N > 0$.

```quote
The second layer attention counts the bigrams of past tokens, as $c$ approaches infinity, at index $i,j$ the attention is (a constant times) a count of how many positions $p<i$, $\bm{x}_{p}=j$ and $\bm{x}_{p-1}=\bm{x}_{i}$. Letting $P=\begin{pmatrix}\mathbf{0}&\mathbf{0}&I^{k\times k}\end{pmatrix}$, the output approaches the probabilities given by empirical bigram statistics.
```

> [!notation]
> - $\tilde P_j$ — the empirical frequency of the next token $j$ among the transitions from the current token in the prefix.
> - $c_j$ — the number of positions in the prefix at which the current token was followed by token $j$.
> - $N$ — the number of observed transitions from the current token in the prefix.

## Remarks

- The source's construction gives these empirical frequencies. The Bayes-optimal predictor under the uniform Dirichlet prior is the smoothed version in [[In-context bigram prediction (definition)]], which adds one pseudo-count per state; the two agree as the number of transitions grows.
- The quote uses $c$ for the constant that makes the attention focus on one position; in this note $c_j$ is a count.