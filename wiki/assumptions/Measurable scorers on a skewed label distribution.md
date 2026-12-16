---
type: assumption
summary: The prediction is any measurable map from the input to a vector of per-class scores, and the training labels have a skewed distribution over the classes.
axis: [data, objective]
source: "[[menon2021longtail]]"
locator: "Sections 2, 3 and 5.2"
review: draft
---

The task is classification with a skewed label distribution over $C$ classes: the class frequencies $\mathrm{f}_1, \ldots, \mathrm{f}_C$ of the training labels sum to one, and the distribution $\mathbb{P}(y)$ over the classes is far from uniform, so that many classes have a very low probability of occurrence. The prediction is any measurable map from the input $x$ to a vector of scores $\hat y \in \mathbb{R}^C$, one score per class, with the prediction the argmax of the scores; no function class is assumed beyond measurability.

```quote
The setting of learning under class imbalance [...] is where the distribution $\mathbb{P}(y)$ is highly skewed, so that many (rare or "tail") labels have a very low probability of occurrence.
```

> [!notation]
> - $\mathrm{f}_y$ — the frequency of class $y$ in the training labels; the source writes it `$\pi_{y}$`, a letter this wiki gives to the ratio of the circumference of a circle to its diameter.
> - $C$ — the number of classes.
> - $\hat y$ — the vector of scores that the model gives to an input; $\hat y_k$ is the score of class $k$.

## Remarks

- The source states its theorems for this class of scorers — no assumption on the function class — so that the results are about the optimum of the expected loss and not about what a network finds.
- The skew of the label distribution is the imbalance itself; the assumption names it as a condition on the setup, since every statement on this subject holds under it.