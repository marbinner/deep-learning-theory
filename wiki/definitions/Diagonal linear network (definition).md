---
type: definition
kind: object
aliases: [Squared-parameterization linear model]
summary: A linear predictor whose coefficients are differences of squared weights, the smallest model in which the scale of the initialization moves the implicit bias between two norms.
axis: architecture
source: "[[woodworth2020kernel]]"
locator: "Section 4, Eq. (3)"
review: draft
---

Write the input as $x \in \mathbb{R}^d$ and the parameters as two vectors $w_+, w_- \in \mathbb{R}^d$. The **diagonal linear network** computes

$$f(x;\theta) = \sum_{j=1}^{d} \bigl( w_{+,j}^2 - w_{-,j}^2 \bigr) x_j ,$$

where the square is entrywise. The model is linear in $x$ and quadratic in the parameters.

```quote
Consider the class of linear functions over $\mathcal{X}=\mathbb{R}^{d}$, with squared parameterization as follows:
[...]
where $\mathbf{z}^{2}$ for $\mathbf{z}\in\mathbb{R}^{d}$ denotes elementwise squaring.
The model can be thought of as a “diagonal” linear neural network (i.e., where the weight matrices have diagonal structure) with $2d$ units.
```

> [!notation]
> - $w_+$, $w_-$ — the two halves of the parameters of the model, each in $\mathbb{R}^d$.
> - $D$ — the depth of the model: the power to which each weight is raised.

## Remarks

- The model has $2d$ parameters for a linear predictor with $d$ coefficients, so for $n < d$ and an input matrix of full row rank the interpolation problem has solutions, which is the regime the source studies, `N` $\ll d$ ([[woodworth2020kernel]], Section 4). Writing a coefficient as a difference of squares is what lets the model be initialized at zero output with $w_+(0) = w_-(0)$ without starting at a saddle point ([[woodworth2020kernel]], Section 4).
- It is the [[Deep linear network (definition)|deep linear network]] of depth two with diagonal weight matrices and the square as the activation of the hidden layer. The same construction with the $D$-th power of each weight, for a positive integer $D$, gives a model homogeneous of that order; Theorems 1-2 ($D=2$) and Theorem 3 ($D\geq3$) show its implicit bias interpolates between the two norms as the scale of the initialization varies (Sections 4 and 5 of [[woodworth2020kernel]]).
- The source calls this the "width-1" model of its Section 4, in contrast with the matrix factorization of its Section 6, where the width is the overparameterization. The wiki has no model-system page for it yet; [[Model systems]] plans one under the name [[Diagonal linear network]].
