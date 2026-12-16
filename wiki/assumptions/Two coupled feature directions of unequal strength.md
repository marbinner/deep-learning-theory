---
type: assumption
summary: "In a binary classification task the neural tangent feature matrix has two coupled feature directions whose singular strengths satisfy s_1 squared greater than s_2 squared."
axis: [data, target]
source: "[[pezeshki2021gradient]]"
locator: "Eq. (15) and Theorem 2"
review: draft
---

The task is binary classification, and the features of Definition 1 (from the label-signed neural tangent random feature matrix) are two-dimensional with coupling matrix

$$U=\begin{pmatrix}\sqrt{1-\delta^2} & -\delta \\ \delta & \sqrt{1-\delta^2}\end{pmatrix}$$

and strengths $s_1^2>s_2^2$.

```quote
For sake of ease of derivations, we consider the two dimensional case where,
[...]
which is equivalent to a $U$ matrix with two blocks
of features with no intra-block coupling and $\delta$ amount of inter-block coupling.
[...]
With definition 1, assuming coupling between features 1 and 2 as in Eq. 15 and $s_{1}^{2}>s_{2}^{2}$
```

> [!notation]
> - $U$ — the matrix whose rows give the weights of the two features in the examples.
> - $\delta$ — the strength of the coupling between the two features.
> - $s_1$ — the singular strength of the stronger feature.
> - $s_2$ — the singular strength of the weaker feature.
> - $Y$ — the diagonal matrix of labels.
> - $\Phi_0$ — the neural tangent random feature matrix at initialization.

## Remarks

The feature directions and strengths are not raw input coordinates: they are the singular directions and values of the label-signed neural tangent random feature matrix $Y\Phi_0$ of Definition 1, so the condition is on the data together with the linearized network. The source remarks after Theorem 2 that the same rationale naturally extends pairwise to higher dimensions, where starvation is defined over pairs of feature directions; Theorem 2 itself is proved for two dimensions.
