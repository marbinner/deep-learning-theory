---
type: definition
kind: quantity
summary: The difference between the probability that an algorithm predicts the observed label of an example and the probability when that example is removed from the training set.
source: "[[feldman2020does]]"
locator: "Definition 4.1"
review: draft
---

For a training sample $S = ((x_1, y_1), \dots, (x_n, y_n))$ and an index $i$, the **label memorization value** of a learning algorithm $\mathcal{A}$ at the $i$-th example is

$$\operatorname{mem}(\mathcal{A}, S, i) = \mathbb{P}_{h \sim \mathcal{A}(S)}\bigl[h(x_i) = y_i\bigr] - \mathbb{P}_{h \sim \mathcal{A}(S^{\setminus i})}\bigl[h(x_i) = y_i\bigr] ,$$

where $S^{\setminus i}$ is $S$ with the $i$-th example removed and $h$ is the predictor that the algorithm outputs. The value is the amount by which seeing the example raises the probability that the algorithm predicts its label; it is positive when the algorithm memorizes the label and zero or negative when it does not.

```quote
For a dataset $S=(x_{i},y_{i})_{i\in[n]}$ and $i\in[n]$ define

$$\mathtt{mem}({\mathcal{A}},S,i):=\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(S)}[h(x_{i})=y_{i}]-\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(S^{\setminus i})}[h(x_{i})=y_{i}],$$

where $S^{\setminus i}$ denotes the dataset that is $S$ with $(x_{i},y_{i})$ removed.
```

> [!notation]
> - $\operatorname{mem}(\mathcal{A}, S, i)$ — the label memorization value of the algorithm at the $i$-th example of the sample.
> - $h$ — the predictor that the learning algorithm outputs.
> - $\mathcal{A}$ — a learning algorithm: a model together with a training procedure.

## Remarks

- The source writes `mem` and the probability `Pr`; the wiki writes $\operatorname{mem}$ and $\mathbb{P}$.
- The definition is per example and per sample. The average over the examples of a sample is related to the generalization gap: the source's Lemma 4.2 shows that its expectation over the sample equals the expected difference between the empirical and the generalization error, up to a term of order $1/n$.
- It is a quantity, not a condition on the setup, so it has no `axis`. The property of an algorithm whose value is bounded by a constant is a separate condition, which the source calls `\gamma`-memorization limited.
- The source notes that the value can be negative, in which case it is the negation of the total variation distance between the distributions of the indicator that the label is predicted.
