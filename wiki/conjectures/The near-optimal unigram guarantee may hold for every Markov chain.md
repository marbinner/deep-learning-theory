---
type: conjecture
summary: "The near-optimal unigram guarantee of Theorem 4.1 may hold for data drawn from any Markov chain, not only those whose every transition has probability at least delta, with the factor rewritten in terms of the entropy rate."
status: open
provenance: published
source: "[[rajaraman2024analysis]]"
locator: "Conjecture 1"
assumes:
  - "[[Tokenizer (definition)]]"
  - "[[Unigram model over tokens]]"
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Tokenization]]"]
review: draft
---

The positive results of [[rajaraman2024analysis]] assume that every transition of the Markov source has probability at least $\delta > 0$ ([[A fixed ergodic Markov source with all transitions bounded away from zero]]). In the spirit of eliminating that assumption: is it possible to establish a version of [[A dictionary of D tokens makes the best unigram model near-optimal on a Markov source]] applicable to data drawn from *any* Markov chain, where the factor $\varepsilon = \log(1/\delta)/0.99\log(D)$ is replaced by

$$\varepsilon = \log\bigl(T\,\mathrm{H}(\pi_{\mathrm{stat}})/\mathrm{H}(P)\bigr)/0.99\log(D) ,$$

the ratio of the unigram lower bound of [[A unigram model over characters pays the entropy of the stationary distribution per position]] to the entropy rate, in place of the ratio of the smallest transition probability to the dictionary size?

```quote
#### Conjecture 1 .

In the spirit of eliminating Assumption 4.2, is it possible to establish a version of Theorem 4.1 applicable to data drawn from any Markov chain, where $\varepsilon=\log(1/\delta)/0.99\log(d)$ is replaced by $\varepsilon=\log(mH(\pi)/H(P))/0.99\log(d)$.
```

> [!notation]
> - $\pi_{\mathrm{stat}}$, $P(\cdot \mid \cdot)$ — the stationary distribution of the source and its transition kernel, as in [[A unigram model over characters pays the entropy of the stationary distribution per position]]; the source writes the stationary distribution `\pi`, which the wiki reserves for the circle constant.
> - $T$ — the length of the sequence the loss is measured on; the source writes it `m`, which the wiki reserves for the width.
> - $D$ — the budget on the number of tokens of the dictionary; the source writes it `d`.

## Evidence

The source's own argument for the conjecture is the analysis of its toy tokenizer of all substrings of a fixed length (Eq. (9)): even without the assumption on the transitions, that tokenizer achieves the optimal cross-entropy to within a factor $2$ once the dictionary size scales as $\exp(T\,\mathrm{H}(\pi_{\mathrm{stat}})/\mathrm{H}(P))$, which is the ratio the conjecture proposes to put in place of $\log(1/\delta)$ (Section 5.3, before Conjecture 1).

## Remarks

- The conjecture is the source's; it asks whether the entropy ratio of the source can replace the minimum-transition-probability ratio in the guarantee, for arbitrary Markov chains.
- Nothing is known beyond the toy tokenizer's factor-$2$ guarantee: the conjecture is open as the source states it.