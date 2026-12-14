---
type: result
summary: "A sequential, sample-splitting variant of BPE trained on nearly D-squared characters learns a dictionary of at most D tokens whose best unigram model is within a factor of two of the optimal loss, up to small errors."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2024analysis]]"
locator: "Theorem 4.7"
assumes:
  - "[[A fixed ergodic Markov source with all transitions bounded away from zero]]"
  - "[[Tokenizer (definition)]]"
  - "[[Unigram model over tokens]]"
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Tokenization]]"]
review: draft
---

Run the sequential, sample-splitting variant of BPE of Algorithm 1 of the source on a dataset of $\Theta(D^2)$ characters from a Markov source that satisfies [[A fixed ergodic Markov source with all transitions bounded away from zero|the condition on the source]]: the dataset is split into $D$ chunks, and in each chunk at most one token is added, the most frequent pair of tokens of the chunk when it appears $\geq \log(D)$ times consecutively in the chunk (the algorithm's test; the prose before the algorithm says "more than $\log(d)$ times" and leaves out "consecutively", and is the looser of the two). For any accuracy parameter in $(0,1)$, the resulting [[Tokenizer (definition)|tokenizer]] satisfies with probability at least $1 - \exp(-\Omega(D\varepsilon_{\mathrm{acc}}^2))$,

$$\min_{Q \in \mathcal{Q}_{1\text{-gram}}} \mathcal{L}_{\mathrm{tok}}(Q \circ \textsf{enc}(\cdot)) \le (2+\varepsilon) \min_{Q} \mathcal{L}_{\mathrm{tok}}(Q) + \varepsilon_{\mathrm{acc}} ,$$

where $\varepsilon = O\bigl(\log(1/\varepsilon_{\mathrm{acc}))\log^3(1/\delta)/(\varepsilon_{\mathrm{acc}}\delta^{9}\log(D))\bigr)$. Unigram models trained on this tokenizer therefore approach the optimal cross-entropy loss up to a factor of $2$.

```quote
#### Theorem 4.7 .

For any $\epsilon\in(0,1)$, run Algorithm 1 on a dataset of $n=\Theta(d^{2})$ characters to learn a dictionary with at most $d$ tokens. The resulting tokenizer $\mathcal{T}$ satisfies with probability $\geq 1-e^{-\Omega(d\epsilon^{2})}$,

$\displaystyle\min_{Q\in\mathcal{Q}_{1\text{-gram}}}\mathcal{L}(Q\circ\textsf{enc}(\cdot))\leq(2+\varepsilon)\min_{Q}\mathcal{L}(Q)+\epsilon$

(20)

where $\varepsilon=O\left(\frac{\log(1/\epsilon)\log^{3}(1/\delta)}{\epsilon\delta^{9}\log(d)}\right)$.
```

> [!notation]
> - $D$ — the budget on the number of tokens of the dictionary; the source writes it `d`.
> - $\delta$ — the smallest transition probability of the source, assumed positive.
> - $\varepsilon_{\mathrm{acc}}$ — the accuracy parameter of the statement, written `\epsilon` in the source; the factor $\varepsilon$ of the source is a different quantity, the extra factor beyond $2$, and is written $\varepsilon$ here as in [[A dictionary of D tokens makes the best unigram model near-optimal on a Markov source]].
> - $\varepsilon$ — the extra factor beyond $2$ in the bound: $\varepsilon = O(\log(1/\varepsilon_{\mathrm{acc}})\log^3(1/\delta)/(\varepsilon_{\mathrm{acc}}\delta^9\log(D)))$.
> - $\mathcal{L}_{\mathrm{tok}}(\cdot)$ — the normalized cross-entropy loss per token of the source's Eq. (10), as in [[A dictionary of D tokens makes the best unigram model near-optimal on a Markov source]]; the source writes it `\mathcal{L}` without argument.
> - $\mathcal{T}$ — the tokenizer the algorithm returns.
> - $Q$ — a likelihood model: a joint distribution over sequences of tokens.

## Proof

The source proves it in Section 4.3. The analysis shows that with high probability the dictionary the algorithm builds encodes fresh strings so that no pair of tokens appears too often, which by the ideas of Theorem 4.3 makes the cross-entropy of its maximum-likelihood model close to optimal; the encoder switches between the greedy encoder and the chunked BPE encoder of Definition 4.6 depending on how many tokens the dictionary holds.

## Remarks

- The guarantee is weaker than that of [[The LZW tokenizer attains the near-optimal unigram bound on Markov sources]] — a factor $2$ rather than $1/(1-\varepsilon)$, a worse dependence on $\delta$, and a dataset of $\Theta(D^2)$ rather than $\widetilde{O}(D)$ characters — and the source says its analysis is correspondingly more involved.
- The sequential variant is not the BPE of practice: it splits the dataset into chunks and learns at most one token per chunk, to avoid the dependencies between merges that make the standard algorithm hard to analyze (Section 4 of the source).
- The source also gives an example of a pathological training dataset on which standard BPE fails to learn a good dictionary for the source at all (Table 1 and the passage around Eq. (14)), so a guarantee for the standard algorithm would require arguing that such datasets are unlikely.