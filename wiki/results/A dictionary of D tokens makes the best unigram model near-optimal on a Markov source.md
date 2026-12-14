---
type: result
summary: "On a Markov source with every transition of probability at least delta, some dictionary of at most D tokens makes the best unigram model within 1/(1-eps) of optimal, learnt from nearly D characters."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2024analysis]]"
locator: "Theorem 4.1"
assumes:
  - "[[A fixed ergodic Markov source with all transitions bounded away from zero]]"
  - "[[Tokenizer (definition)]]"
  - "[[Unigram model over tokens]]"
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Tokenization]]"]
review: draft
---

Consider a Markov data source that satisfies [[A fixed ergodic Markov source with all transitions bounded away from zero|the condition on the source]]: ergodic, with every transition of probability at least $\delta > 0$. Let $D$ be a budget on the size of the dictionary. Then there exists a [[Tokenizer (definition)|tokenizer]] with at most $D$ tokens and encoding function $\textsf{enc}(\cdot)$ such that the best [[Unigram model over tokens|unigram model]] over its tokens achieves

$$\min_{Q \in \mathcal{Q}_{1\text{-gram}}} \mathcal{L}_{\mathrm{tok}}(Q \circ \textsf{enc}(\cdot)) \le \frac{1}{1-\varepsilon} \min_{Q'} \mathcal{L}_{\mathrm{tok}}(Q') ,$$

where $\varepsilon = \log(1/\delta)/0.99\log(D)$, assumed to be less than $1$, and the constant $0.99$ can be made arbitrarily close to $1$. Furthermore, a tokenizer satisfying this bound with probability at least $1 - D^{-\Omega_\delta(\log D)}$ can be learnt from a dataset of $\widetilde{O}_\delta(D)$ characters.

```quote
#### Theorem 4.1 .

Consider a Markov data generating process which satisfies Assumption 4.2. Let $d$ denote a budget on the size of the dictionary. Then, there exists a tokenizer with at most $d$ tokens and encoding function $\textsf{enc}(\cdot)$, such that,

$\displaystyle\min_{\mathcal{Q}\in\mathcal{Q}_{1\text{-gram}}}\mathcal{L}(Q\circ\textsf{enc}(\cdot))\leq\frac{1}{1-\varepsilon}\min_{Q^{\prime}}\mathcal{L}(Q^{\prime})$

(11)

where $\varepsilon$ is $\log(1/\delta)/0.99\log(d)$33
3

$\varepsilon$ is assumed to be $<1$ in this statement. The constant $0.99$ can be made arbitrarily close to $1$.. Furthermore, a tokenizer satisfying eq. 11 with probability $\geq 1-d^{-\Omega_{\delta}(\log(d))}$ can be learnt from a dataset of $\widetilde{O}_{\delta}(d)$ characters.
```

> [!notation]
> - $D$ — the budget on the number of tokens of the dictionary; the source writes it `d`.
> - $\delta$ — the smallest transition probability of the source, assumed positive; in Example 2.2 of [[rajaraman2024analysis]] the two switching probabilities of the chain are both equal to $1-\delta$, so there $\delta$ is the probability a run continues rather than the smallest transition probability in general.
> - $\varepsilon$ — the factor by which the best unigram model over the tokens exceeds the optimal loss: $\varepsilon = \log(1/\delta)/0.99\log(D)$, assumed less than $1$.
> - $\mathcal{L}_{\mathrm{tok}}(\cdot)$ — the normalized cross-entropy loss per token: the limit, as the length of the sequence grows, of the loss on the sequence divided by its length (the source's Eq. (10)); the source writes it `\mathcal{L}` without argument, which the wiki reserves for the training objective.
> - $\textsf{enc}(\cdot)$ — the encoding function of the tokenizer: strings of characters to sequences of tokens.
> - $Q, Q'$ — likelihood models: joint distributions over sequences of tokens.

## Proof

The source proves it in Sections 4.1 and 4.3, through Theorem 4.3, a reduction that bounds the loss of any tokenizer whose greedy encoder typically encodes fresh strings into few long tokens, and a construction of a dictionary with that property from the source's statistics.

## Remarks

- The theorem is an existence result about dictionaries: it names no algorithm. The source shows that two algorithms, LZW and a sequential variant of BPE, attain the bound ([[The LZW tokenizer attains the near-optimal unigram bound on Markov sources]], [[Sequential BPE attains the unigram bound up to a factor of two]]), and that neither learns a unigram likelihood model while building its dictionary.
- The factor $\frac{1}{1-\varepsilon}$ tends to $1$ as the dictionary budget grows: $\varepsilon = \log(1/\delta)/0.99\log(D)$, so the dictionary size needed to reach a factor $2$ is $D \approx 1/\delta^2$, against $\exp((1/\delta)\log(1/\delta))$ for the toy tokenizer of all substrings of a fixed length (the passage after Theorem 4.1).
- The statement is about the best unigram model trained optimally over the tokens, not about a transformer trained by gradient descent; the source states that its results do not establish guarantees for transformers (Section 5.1).