---
type: definition
kind: object
title: "Random features model (definition)"
summary: A two-layer network with a fixed random first layer, whose output weights are fitted by ridge regression.
axis: [architecture, objective]
source: "[[mei2022generalization]]"
locator: "Eqs. (1) and (2)"
models: ["[[Random features model]]"]
review: draft
---

Draw weights $w_1, \dots, w_m \in \mathbb{R}^d$ independently from a fixed distribution and do not train them. The **random features model** is the function

$$f(x; a) = \frac{1}{\sqrt{m}} \sum_{j=1}^{m} a_j \, \varphi(w_j^\top x),$$

with activation $\varphi$ and trainable coefficients $a \in \mathbb{R}^m$. The coefficients are fitted to $n$ training points by ridge regression,

$$\hat a = \arg\min_a \; \frac{1}{n} \sum_{i=1}^{n} \bigl(y_i - f(x_i; a)\bigr)^2 + \lambda \lVert a \rVert^2 ,$$

and the limit $\lambda \to 0$ gives the least squares fit of minimum norm.

> [!notation]
> - $a$ — the trainable coefficients, one for each feature; $\hat a$ is their fitted value.

## Remarks

Papers normalize the model differently, and the form above is this wiki's. [[mei2022generalization]] write `N` for the number of features, omit the factor $1/\sqrt{m}$, scale the argument of the activation by $1/\sqrt{d}$ with weights of norm $\sqrt{d}$, and write the penalty as $(m\lambda/d) \lVert a \rVert^2$. The models are the same up to a rescaling of the coefficients and of the penalty.
