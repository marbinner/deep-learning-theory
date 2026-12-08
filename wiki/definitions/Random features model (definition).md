---
type: definition
title: "Random features model (definition)"
summary: A two-layer network with a fixed random first layer, whose output weights are fitted by ridge regression.
source: "[[mei2022generalization]]"
locator: "Eqs. (1) and (2)"
models: ["[[Random features model]]"]
review: draft
---

Draw weights $w_1, \dots, w_N \in \mathbb{R}^d$ independently from a fixed distribution and do not train them. The **random features model** is the function

$$f(x; a) = \frac{1}{\sqrt{N}} \sum_{j=1}^{N} a_j \, \varphi(w_j^\top x),$$

with activation $\varphi$ and trainable coefficients $a \in \mathbb{R}^N$. The coefficients are fitted to $n$ training points by ridge regression,

$$\hat a = \arg\min_a \; \frac{1}{n} \sum_{i=1}^{n} \bigl(y_i - f(x_i; a)\bigr)^2 + \lambda \lVert a \rVert^2 ,$$

and the limit $\lambda \to 0$ gives the least squares fit of minimum norm.

> [!notation]
> - $w_j$ — the weight vector of feature $j$: random, and not trained.
> - $a$ — the trainable coefficients, one for each feature; $\hat a$ is their fitted value.

## Remarks

Papers normalize the model differently, and the form above is this wiki's. [[mei2022generalization]] omit the factor $1/\sqrt{N}$, scale the argument of the activation by $1/\sqrt{d}$ with weights of norm $\sqrt{d}$, and write the penalty as $(N\lambda/d) \lVert a \rVert^2$. The models are the same up to a rescaling of the coefficients and of the penalty.
