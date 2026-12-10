---
type: definition
kind: procedure
summary: The mistake-driven rule that adds a misclassified input, multiplied by its label, to the weight vector.
axis: algorithm
models: ["[[Perceptron]]"]
source: "[[orabona2019online]]"
locator: "Algorithm 2 and Section 8.2"
assumes: ["[[Zero initialization]]"]
review: draft
---

Given a sequence of labelled inputs $(x_t, y_t)$ for $t = 1, \dots, T$ with $y_t \in \{-1, 1\}$, the **perceptron algorithm** starts from $w_1 = 0$ and, at each round $t$, predicts $\operatorname{sign}(w_t^\top x_t)$ with the [[Perceptron (definition)|perceptron]] of weight vector $w_t$. If the prediction is wrong it sets

$$w_{t+1} = w_t + y_t x_t ,$$

and otherwise it leaves $w_{t+1} = w_t$. Only the rounds on which it makes a mistake change the weight vector, so the final weight vector is a sum of the misclassified inputs, each multiplied by its label.

```quote
The oldest algorithm we have to minimize the modified regret in (8.1) is the Perceptron algorithm, in Algorithm 2. The Perceptron algorithm updates the current prediction $\boldsymbol{x}_{t}$ moving in the direction of the current sample multiplied by its label.
```

> [!notation]
> - $T$ — the number of rounds of the algorithm.

## Remarks

- The source starts the algorithm at the zero vector, as step 1 of its Algorithm 2; this note names that as [[Zero initialization]].
- The update has no learning rate. The source notes that scaling the update by a constant leaves every prediction and every mistake unchanged, because the prediction depends on the sign of the inner product alone (Section 8.2).
- The rule does not minimize the loss it is compared against: the source notes that the perceptron is not online subgradient descent on the hinge losses of its competitors, although its proof writes it as online subgradient descent on the linear losses built from the misclassified inputs (Section 8.2).
