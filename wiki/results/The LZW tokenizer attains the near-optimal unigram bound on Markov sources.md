---
type: result
summary: "The LZW tokenizer, trained on a dataset of length at most D, learns a dictionary of at most D tokens whose best unigram model is within 1/(1-eps) of the optimal loss on a Markov source, with high probability."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2024analysis]]"
locator: "Theorem 4.5"
assumes:
  - "[[A fixed ergodic Markov source with all transitions bounded away from zero]]"
  - "[[Tokenizer (definition)]]"
  - "[[Unigram model over tokens]]"
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Tokenization]]"]
review: draft
---

Train the LZW tokenizer on a dataset of length at most $D$ over the characters of a Markov source that satisfies [[A fixed ergodic Markov source with all transitions bounded away from zero|the condition on the source]]: the dictionary grows to at most $D$ tokens, each new token the shortest prefix of the remaining dataset that is not yet a token. Then with probability at least $1 - D^{-O_\delta(\log D)}$, the [[Tokenizer (definition)|tokenizer]]'s greedy encoding satisfies

$$\min_{Q \in \mathcal{Q}_{1\text{-gram}}} \mathcal{L}_{\mathrm{tok}}(Q \circ \textsf{enc}_{\text{gre}}(\cdot)) \le \frac{\min_{Q} \mathcal{L}_{\mathrm{tok}}(Q)}{1-\varepsilon} ,$$

where $\varepsilon = \log(1/\delta)/0.99\log(D)$ and the constant $0.99$ can be made arbitrarily close to $1$. This is the guarantee of [[A dictionary of D tokens makes the best unigram model near-optimal on a Markov source]], attained by an algorithm that never looks at a unigram likelihood model.

```quote
#### Theorem 4.5 .

Suppose the LZW tokenizer is trained on a dataset of length at most $d$ (thereby learning a dictionary with at most $d$ tokens). For Markov sources satisfying Assumption 4.2, with probability $\geq 1-d^{-O_{\delta}(\log(d))}$, the resulting tokenizer satisfies,

$\displaystyle\min_{Q\in\mathcal{Q}_{1\text{-gram}}}\mathcal{L}(Q\cdot\textsf{enc}_{\text{gre}}(\cdot))\leq\frac{\min_{Q}\mathcal{L}(Q)}{1-\varepsilon}.$

(13)

where $\varepsilon=\frac{\log(1/\delta)}{0.99\log(d)}$44
4

The constant $0.99$ can be made arbitrarily close to $1$..
```

> [!notation]
> - $D$ — the budget on the number of tokens of the dictionary, and the length of the dataset the tokenizer is trained on; the source writes it `d`.
> - $\delta$ — the smallest transition probability of the source, assumed positive.
> - $\varepsilon$ — the factor by which the best unigram model over the tokens exceeds the optimal loss: $\varepsilon = \log(1/\delta)/0.99\log(D)$.
> - $\mathcal{L}_{\mathrm{tok}}(\cdot)$ — the normalized cross-entropy loss per token of the source's Eq. (10), as in [[A dictionary of D tokens makes the best unigram model near-optimal on a Markov source]]; the source writes it `\mathcal{L}` without argument.
> - $\textsf{enc}_{\text{gre}}(\cdot)$ — the greedy encoding of the tokenizer, as a function of its two parts; it emits, at each position, the longest token of the dictionary that matches the string from there. The source writes the subscript `gre` for greedy; this note declares the subscripted function as its own symbol.
> - $Q$ — a likelihood model: a joint distribution over sequences of tokens.

## Proof

The source proves it in Section A.6, by reading the dictionary LZW builds as a digital search tree over the substrings of the source: every substring of probability at least $D^{-0.99}$ is learnt as a token with high probability, so the greedy encoder's tokens have probability at most $O(D^{-0.99})$ under the source, which bounds the cross-entropy of its maximum-likelihood model and gives the guarantee through Theorem 4.3.

## Remarks

- LZW builds its dictionary purely from the statistics of the training string — the shortest unseen prefix becomes the next token — and never fits a unigram model, yet attains the existential bound of [[A dictionary of D tokens makes the best unigram model near-optimal on a Markov source]].
- The guarantee is with high probability over the training dataset: the failure probability is $D^{-O_\delta(\log D)}$.
- The dictionary of LZW has the prefix property: if a substring is a token, all of its prefixes are tokens too (Section 4.2 of the source).