---
type: definition
kind: property
aliases: [Label memorization]
summary: How much more likely a learning algorithm is to predict a training label correctly because that example is in the training set.
source: "[[feldman2020does]]"
locator: "Definition 4.1"
about: ["[[Memorization and the long tail]]"]
review: draft
---

For a training set $S = ((x_1, y_1), \dots, (x_n, y_n))$ and an index $i \in [n]$, the **label memorization** of the example $(x_i, y_i)$ by the learning algorithm $A$ is

$$\operatorname{mem}(A, S, i) := \mathbb{P}_{h \sim A(S)}[h(x_i) = y_i] - \mathbb{P}_{h \sim A(S \setminus i)}[h(x_i) = y_i],$$

where $S \setminus i$ is the training set with the example $(x_i, y_i)$ removed and the probabilities are over the randomness of the algorithm. The label is memorized when this value is larger than some fixed positive constant, such as $0.5$: the algorithm fits the label although the label is hard to predict from the rest of the dataset.

> [!notation]
> - $A$ — a learning algorithm: it maps a training set to a distribution over predictors. The source writes the algorithm as `A` in calligraphic font.
> - $h$ — a predictor drawn from the distribution that the algorithm returns.
> - $\operatorname{mem}(A, S, i)$ — the label memorization of the example $i$ of the training set $S$ by the algorithm $A$: the increase in the probability of predicting its label correctly when the example is in the training set.

```quote
#### Definition 4.1 .

For a dataset $S=(x_{i},y_{i})_{i\in[n]}$ and $i\in[n]$ define

$$\mathtt{mem}({\mathcal{A}},S,i):=\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(S)}[h(x_{i})=y_{i}]-\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(S^{\setminus i})}[h(x_{i})=y_{i}],$$

where $S^{\setminus i}$ denotes the dataset that is $S$ with $(x_{i},y_{i})$ removed.
```

## Remarks

- The source writes the algorithm as `A` in calligraphic font and the value as `mem`; here the value is $\operatorname{mem}(A, S, i)$.
- The value can be negative, in which case it is the negation of a total variation distance; the source says that for most practical algorithms it expects it to be non-negative, and thinks of a label as memorized when it is larger than a fixed positive constant.
- The average of $\operatorname{mem}(A, S, i)$ over the draw of $S$ equals the expected [[Generalization gap (definition)|generalization gap]] of the algorithm (Lemma 4.2 of the source), so a large generalization gap implies that a significant fraction of labels is memorized.
- Leave-one-out stability upper bounds the expected memorization (eq. (9) of the source), which relates the notion to [[Algorithmic stability]].
