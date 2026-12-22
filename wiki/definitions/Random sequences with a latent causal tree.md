---
type: definition
kind: object
axis: [data, target]
summary: Sequences in which every token is drawn given the token at one earlier parent position. The parents are the same in all sequences, and the transition matrix is drawn anew for each.
source: "[[nichani2024transformers]]"
locator: "Section 2.2, Task 1"
about: ["[[In-context learning]]", "[[Markov chain sequence data]]"]
review: draft
---

Fix a length $T$ and an alphabet of $q$ symbols. Fix also, for every position $i<T$, either one earlier **parent** position $\operatorname{pa}(i)<i$ or no parent. The parents form a set of trees on the positions, the latent causal graph. It is the same in all sequences, and the model is not told what it is. A **random sequence with a latent causal tree** is drawn as follows.

1. Draw a $q\times q$ transition matrix $P$ from a prior over irreducible and aperiodic Markov chains. Let $\mu_P$ be its stationary distribution.
2. For $i=1,\dots,T-1$, draw the token $z_i$ from $\mu_P$ if $i$ has no parent, and otherwise from row $z_{\operatorname{pa}(i)}$ of $P$.
3. Draw the last token $z_T$ uniformly from the alphabet, independent of the rest.

The input is $z_1,\dots,z_T$. The target is a token drawn from row $z_T$ of $P$. To predict it, a model has to know which position is the parent of which, and to estimate row $z_T$ of $P$ from the sequence.

```quote
The task fixes a latent causal structure, unknown to the transformer, and samples each sequence from a different distribution which respects the causal structure. [...] For $i=1,\ldots,T-1$, sample $s_{i}\sim\mu_{\pi}$ if $p(i)=\emptyset$. Otherwise sample $s_{i}\sim\pi(\cdot|s_{p(i)})$. [...] Return the input $x=s_{1:T}$ and the target $y=s_{T+1}$.
```

> [!notation]
> - $T$ — the length of the input sequence.
> - $q$ — the number of symbols in the alphabet.
> - $\operatorname{pa}(i)$ — the parent of position $i$, an earlier position.
> - $P$ — the transition matrix of the sequence: $P_{ss'}$ is the probability of the symbol $s'$ after the symbol $s$.
> - $\mu_P$ — the stationary distribution of the chain with transition matrix $P$.
> - $z_i$ — the token at position $i$.
> - $s$ — a symbol of the alphabet; $s'$ is a second one.

## Remarks

- **Markov chains.** If the parent of every position is the position before it, the first $T-1$ tokens are a Markov chain. The task is then close to [[Markov chain sequence data (definition)|Markov chain sequence data]], where the prediction is asked at every position.
- **Pairs of inputs and outputs.** If the parent of position $2k$ is position $2k-1$ and the odd positions have no parent, the sequence is a list of pairs with one unknown rule (Section 2.3 of the source).
- The parents are a fact on positions that all sequences share, so they can be stored in the weights. The matrix $P$ is new in every sequence, so it can only be read from the context.
- The source writes the matrix as `π`, the alphabet size as `S` and the tokens as `s_i`. In this wiki these letters have other meanings.
- A version in which a token has several parents: [[Random sequences with several causal parents per token]].
