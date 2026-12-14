---
type: definition
kind: object
summary: "A likelihood model over token sequences that assigns every token an independent probability, times a measure on the number of tokens: the model a next-token predictor reduces to when the tokens carry no context it uses."
axis: [target]
source: "[[rajaraman2024analysis]]"
locator: "Section 2.1"
review: draft
---

Fix a dictionary $\mathcal{W}$ of tokens. A **unigram model** over $\mathcal{W}$ assigns to a sequence of tokens $(\bm{t}_1, \dots, \bm{t}_j)$ the probability

$$Q(\bm{t}_1, \dots, \bm{t}_j) = Q_{\#}(j) \prod_{i=1}^{j} Q_{\mathrm{tok}}(\bm{t}_i) ,$$

where $Q_{\#}$ is a measure on the number of tokens and $Q_{\mathrm{tok}}$ is a probability measure on $\mathcal{W}$. The tokens are drawn independently of one another under $Q$, whatever the source that produced them; the family of all such models for one dictionary is written $\mathcal{Q}_{1\text{-gram}}$.

```quote
Formally, for a dictionary Dict, the unigram family of models, $\mathcal{Q}_{1\text{-gram}}$, is defined as below: $Q\in\mathcal{Q}_{1\text{-gram}}$ associates the probability $Q(\bm{t}_{1},\bm{t}_{2},\cdots,\bm{t}_{j})=Q_{\#}(j)\prod_{i=1}^{j}Q_{\text{tok}}(\bm{t}_{i})$ to the sequence of tokens $(\bm{t}_{1},\cdots,\bm{t}_{j})$ for some measures $Q_{\#}$ and $Q_{\text{tok}}$ supported on $\mathbb{N}$ and Dict respectively.
```

> [!notation]
> - $Q$ — a likelihood model: a joint distribution over sequences of tokens.
> - $\mathcal{W}$ — the dictionary of tokens the model ranges over; the source writes it `Dict`. The wiki writes the data distribution $\mathcal{D}$, so this note writes the dictionary $\mathcal{W}$.
> - $\mathcal{Q}_{1\text{-gram}}$ — the family of all unigram models over one dictionary.
> - $\bm{t}_i$ — the $i$-th token of the sequence.
> - $Q_{\#}$ — the measure the unigram model puts on the number of tokens of the sequence.
> - $Q_{\mathrm{tok}}$ — the probability measure the unigram model puts on a single token of the dictionary; the same for every position.

## Remarks

- The source writes the token probability `Q_{\text{tok}}` and the length measure `Q_{\#}`; this note keeps both, the token measure written upright, as the wiki writes upright the names of measures.
- A unigram model over tokens is the model the [[In-context bigram prediction (definition)|bigram strategy]] of [[Markov chain sequence data (definition)]] competes with in that setting: there it treats the tokens as independent draws and estimates the stationary distribution from their frequencies.
- The source observes empirically that transformers trained on data from the switching process learn an in-context unigram model over characters for order $k \ge 2$ (Section 2.1), which is why the family is the object its lower bound is stated for.