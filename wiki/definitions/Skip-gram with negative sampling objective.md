---
type: definition
kind: object
axis: [objective, architecture]
summary: The objective of skip-gram with negative sampling, a bilinear score between a word vector and a context vector trained to separate observed pairs from random ones.
source: "[[Levy and Goldberg (2014)]]"
locator: "Section 2, Equations (1) and (2)"
uses: ["[[Word-context co-occurrence data]]"]
review: draft
---

**Skip-gram with negative sampling** assigns each word $a$ a vector $u_a \in \mathbb{R}^r$ and each context $z$ a vector $v_z \in \mathbb{R}^r$, and scores a pair by their inner product. The score is read as the probability that the pair came from the corpus, through the logistic function of the inner product, and the objective is the sum over the observed pairs of the log probability of the pair plus the expected log probability that a randomly drawn context is *not* the pair:

$$\mathcal{J} = \sum_{a} \sum_{z} n_{az} \Bigl( \log \varsigma(u_a^\top v_z) + \kappa \, \mathbb{E}_{z' \sim n_{z}/n}\bigl[ \log \varsigma(-u_a^\top v_{z'}) \bigr] \Bigr) , \qquad \varsigma(x) = \frac{1}{1 + \exp(-x)} ,$$

where the expectation is over a context $z'$ drawn from the unigram distribution of the corpus. The model is a bilinear factorization: the two matrices whose rows are the $u_a$ and the $v_z$ multiply to a matrix of scores, and the number of dimensions $r$ is a choice of the model.

```quote
The negative sampling objective tries to maximize $P(D = 1 \mid w,c)$ for observed $(w,c)$ pairs while maximizing $P(D = 0 \mid w,c)$ for randomly sampled "negative" examples (hence the name "negative sampling"), under the assumption that randomly selecting a context for a given word is likely to result in an unobserved $(w,c)$ pair. SGNS's objective for a single $(w,c)$ observation is then: [...] $\log \sigma(\vec w \cdot \vec c) + k \cdot \mathbb{E}_{c_N \sim P_D}[\log \sigma(-\vec w \cdot \vec c_N)]$ [...] The global objective then sums over the observed $(w,c)$ pairs in the corpus:
```

> [!notation]
> - $u_a$ — the vector of the word $a$, a row of the word matrix.
> - $v_z$ — the vector of the context $z$, a row of the context matrix.
> - $r$ — the embedding dimension: the number of entries of each vector.
> - $\kappa$ — the number of negative samples drawn for each observed pair; the source writes `k`.
> - $\varsigma$ — the logistic function.
> - $\mathcal{J}$ — the objective: the quantity that training maximizes.

## Remarks

- The source writes `w` for the word vector and `c` for the context vector, and `d` for the embedding dimension. This page uses $u_a$ and $v_z$ for the vectors and $r$ for the dimension, because $w$ is the weight vector of a unit and $d$ the input dimension in the notation of the wiki.
- The source maximizes the objective; a training algorithm minimizes its negative. The definition is of the objective, not of an optimizer: which algorithm is run, and how long, is not part of it.
- The expectation over negative contexts is written as an average over one draw in the objective of a single pair, and the objective over the corpus weights each pair by its count $n_{az}$ (Section 2, Equations (3) and (4)).
- The name is the source's: skip-gram with negative sampling, abbreviated SGNS. The word vectors are the rows of the first matrix and are the ones used as embeddings; the context vectors are usually discarded (Section 3).
