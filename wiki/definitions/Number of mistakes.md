---
type: definition
kind: quantity
summary: The number of rounds on which an online learner's predicted label differs from the true label.
source: "[[orabona2019online]]"
locator: "Section 8"
review: draft
---

For a sequence of labelled inputs $(x_t, y_t)$ for $t = 1, \dots, T$ and predicted labels $\tilde y_t \in \{-1, 1\}$, the **number of mistakes** is the number of rounds on which the prediction is wrong:

$$\sum_{t} \mathbf{1}[\tilde y_t \ne y_t] ,$$

where the sum runs over the $T$ rounds.

```quote
The aim of the online algorithm is to minimize the number of mistakes it does compared to some best fixed classifier.
```

> [!notation]
> - $T$ — the number of rounds of the algorithm.
> - $\tilde y_t$ — the label predicted at round $t$.

## Remarks

- The source measures an online classifier by its regret against a fixed competitor, and the number of mistakes is the part of that regret that the algorithm pays; the competitor's loss is a convex surrogate, since the zero-one loss is not convex (Chapter 8).
- The quantity counts rounds, not examples: an example that is predicted wrongly several times is counted each time.
