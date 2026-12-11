---
type: definition
kind: quantity
summary: The logarithm of the ratio of the joint probability of a word and a context to the product of their marginal probabilities, estimated from the counts of a corpus.
source: "[[Levy and Goldberg (2014)]]"
locator: "Section 3.3, Equations (9) and (10)"
uses: ["[[Word-context co-occurrence data]]"]
review: draft
---

The **pointwise mutual information** of a word $a$ and a context $z$ is the logarithm of the ratio of their joint probability to the product of their marginal probabilities; estimated from the counts of [[Word-context co-occurrence data]], it is

$$\mathrm{PMI}(a,z) = \log \frac{n_{az} \, n}{n_a \, n_z} .$$

```quote
Pointwise mutual information is an information-theoretic association measure between a pair of discrete outcomes $x$ and $y$, defined as: [...] $\mathrm{PMI}(x,y) = \log\frac{P(x,y)}{P(x)P(y)}$ (9) In our case, $\mathrm{PMI}(w,c)$ measures the association between a word $w$ and a context $c$ by calculating the log of the ratio between their joint probability (the frequency in which they occur together) and their marginal probabilities (the frequency in which they occur independently). PMI can be estimated empirically by considering the actual number of observations in a corpus: [...] $\mathrm{PMI}(w,c) = \log\frac{\#(w,c)\cdot|D|}{\#(w)\cdot\#(c)}$ (10) The use of PMI as a measure of association in NLP was introduced by Church and Hanks [8] and widely adopted for word similarity tasks [11, 27, 29].
```

> [!notation]
> - $\mathrm{PMI}$ — the pointwise mutual information of a pair of items, a word and a context or two words.

## Remarks

- The source writes the counts as `#(w,c)`, `#(w)`, `#(c)` and `|D|`; this page writes $n_{az}$, $n_a$, $n_z$ and $n$, the counts of [[Word-context co-occurrence data]].
- The quantity is not bounded: a pair that occurs more often than independence predicts has a positive value, one that occurs less often a negative value, and a pair that was never observed has minus infinity (Section 3.3).
- The source attributes the use of pointwise mutual information as a measure of association in natural language processing to Church and Hanks and notes that it was widely adopted for word similarity tasks (Section 3.3).
- It is a scalar for one pair. Over all pairs it is a matrix, and the matrix shifted by the logarithm of the number of negative samples is the [[shifted pointwise mutual information matrix]].