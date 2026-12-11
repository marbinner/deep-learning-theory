---
type: assumption
summary: The embedding dimension is much smaller than the number of words, the proportion at which the word vectors can be isotropic in that many dimensions.
axis: regime
source: "[[arora2016latent]]"
locator: "Section 1 and Section 2, model details"
review: draft
---

The embedding dimension $r$ is much smaller than the number of words in the vocabulary $\mathcal{W}$: the source states that having as many vectors as there are words be isotropic in $r$ dimensions requires $r$ to be much smaller than that number, and its model also takes $r$ to be at most the number of words.

```quote
Having $n$ vectors be isotropic in $d$ dimensions requires $d\ll n$. [...] Let $n$ denote the number of words and $d$ denote the dimension of the discourse space, where $1\leq d\leq n$.
```

> [!notation]
> - $r$ — the embedding dimension: the number of entries of each vector.
> - $\mathcal{W}$ — the vocabulary: the finite set of words that the corpus is made of.

## Remarks

- The source writes `n` for the number of words and `d` for the dimension of the discourse space; this page writes the vocabulary and $r$, because $n$ is the number of training examples and $d$ the input dimension in the notation of the wiki.
- The source introduces the requirement in Section 1, as what the isotropy of the word vectors needs, and repeats the weaker bound $1 \le d \le n$ in the model details. The error of Theorem 2.2 is a function of both sizes.
- The condition is on the proportion of the two sizes and not on the algorithm: it is what lets the sums of the exponentials of the inner products concentrate.