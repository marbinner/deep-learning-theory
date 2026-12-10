---
type: definition
kind: object
summary: A linear predictor with a thresholded output, which classifies an input by the sign of its inner product with one weight vector.
axis: architecture
models: ["[[Perceptron]]"]
source: "[[orabona2019online]]"
locator: "Section 8"
review: draft
---

A **perceptron** is a [[linear predictor]] whose output is thresholded: with a weight vector $w \in \mathbb{R}^d$ and an input $x \in \mathbb{R}^d$ it predicts the class

$$f(x; w) = \operatorname{sign}(w^\top x),$$

for labels in $\{-1, 1\}$. Its decision boundary is the hyperplane $\{x : w^\top x = 0\}$, and the two sides of that hyperplane are the two classes it can tell apart.

```quote
We will focus on linear classifiers, that predicts with the sign of the inner product between a vector $\boldsymbol{x}_{t}$ and the input features $\boldsymbol{z}_{t}$. Hence, $\tilde{y}_{t}={\rm sign}(\langle\boldsymbol{z}_{t},\boldsymbol{x}_{t}\rangle)$.
```

> [!notation]
> - $\operatorname{sign}$ — the sign of its argument: $+1$ if it is positive, $-1$ if it is negative, and $0$ if it is zero.

## Remarks

- The source has no bias term. A bias is included by appending a coordinate equal to one to every input, as for [[Linear predictor]]; the boundary then need not pass through the origin. The source writes the weight vector as `x_t` and the input as `z_t`, and this note writes them as $w$ and $x$.
- The perceptron is the model. The rule that finds $w$ from data is the [[Perceptron algorithm (definition)|perceptron algorithm]], and the literature uses the same name for the model, the algorithm and a family of networks; the source notes that Rosenblatt introduced a family of algorithms characterized by a certain architecture ([[orabona2019online]], Section 8.3).
- For every $w$, the sets $\{x : w^\top x > 0\}$ and $\{x : w^\top x < 0\}$ lie on opposite sides of the hyperplane $w^\top x = 0$.
