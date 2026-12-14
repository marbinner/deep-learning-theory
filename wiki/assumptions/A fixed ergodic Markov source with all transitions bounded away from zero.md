---
type: assumption
summary: "The data is one fixed ergodic Markov source over a finite alphabet of characters, every transition of which has probability at least delta, and the model sees long sequences drawn from it."
axis: data
source: "[[rajaraman2024analysis]]"
locator: "Assumption 4.2"
review: draft
---

The data is a single fixed ergodic Markov source over a finite alphabet $\mathcal{A}$ of characters: a sequence is drawn by walking the chain, the first character from the stationary distribution and each next character from the transition kernel $P(\cdot \mid \cdot)$, and every transition has probability at least $\delta > 0$,

$$\min_{a, a' \in \mathcal{A}} P(a' \mid a) = \delta > 0 .$$

The model is trained on a long sequence sampled from this source and evaluated on fresh sequences of the same length from the same source, with the per-token cross-entropy loss taken as the length of the sequence grows without bound.

```quote
Assume that the data source is an ergodic Markov process with transition $P(\cdot|\cdot)$ and stationary distribution $\pi$. Assume that $\min_{a,a^{\prime}\in\mathcal{A}}P(a^{\prime}|a)\triangleq\delta>0$.
```

> [!notation]
> - $\mathcal{A}$ — the finite alphabet of characters that the source draws from.
> - $a, a'$ — characters of the alphabet: $a$ the current one, $a'$ the next.
> - $P(\cdot \mid \cdot)$ — the transition kernel of the Markov source: $P(a' \mid a)$ is the probability of the next character $a'$ given the current character $a$.
> - $\delta$ — the smallest transition probability of the source, assumed positive; in Example 2.2 of [[rajaraman2024analysis]] the two switching probabilities of the chain are both equal to $1-\delta$, so there $\delta$ is the probability a run continues rather than the smallest transition probability in general.

## Remarks

- The condition is about the data alone: it says nothing about the tokenizer, the dictionary or the model that is trained on the sequences.
- It is a different data model from [[Markov chain sequence data (definition)]]: there each training sequence is drawn from its own transition matrix sampled from a prior, and the model reads the transitions in its context; here the source is one fixed chain and the model sees its statistics only through the training sequence.
- The lower bound $\delta > 0$ on every transition rules out chains with unreachable states; the source states that dropping it is open (Conjecture 1 of [[rajaraman2024analysis]]).
- The source writes the stationary distribution as `\pi` and the sequence length as `m`, and this wiki reserves both letters; the note speaks of the stationary distribution and of long sequences in words, and the source's normalized loss $\mathcal{L}(\cdot) = \lim_{m \to \infty} \frac{1}{m} \mathcal{L}_m(\cdot)$ is the per-token cross-entropy of the next token, the [[Cross-entropy loss]] of Eq. (10) of [[rajaraman2024analysis]].