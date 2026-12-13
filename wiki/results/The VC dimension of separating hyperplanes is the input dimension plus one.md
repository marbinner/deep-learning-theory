---
type: result
summary: The affine hyperplanes in d dimensions shatter some set of d plus one points and no set of d plus two, so their VC dimension is d plus one.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Section 10"
assumes: ["[[Linear predictor]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[VC dimension (definition)]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $\mathcal{F}$ be the class of affine hyperplanes in $\mathbb{R}^d$: the binary functions that label each input by the side of a hyperplane on which it lies. This is the class of [[Linear predictor|linear predictors]] on the inputs $\tilde x = (x, 1) \in \mathbb{R}^{d+1}$, read through the sign of the output. Then $\operatorname{VCdim}(\mathcal{F}) = d + 1$: some set of $d + 1$ inputs is shattered by $\mathcal{F}$, and no set of $d + 2$ inputs is.

```quote
The VC dimension of separating hyperplanes in $\mathbb{R}^{n}$ is $n+1$, while the Popper dimension of separating hyperplanes is always $2$, independent of $n$.
```

> [!notation]
> - $\tilde x$ — the input with a constant coordinate appended: $\tilde x = (x, 1) \in \mathbb{R}^{d+1}$.

## Proof

The source states the value in Section 10 as a classical fact and does not prove it there. A sketch has two halves.

Some set of $d + 1$ inputs is shattered: take $d + 1$ affinely independent points $x_1, \dots, x_{d+1}$ in $\mathbb{R}^d$. The matrix whose row $i$ is $\tilde x_i^\top$ is invertible, so for every labeling $y \in \{-1, +1\}^{d+1}$ there is a weight vector $w \in \mathbb{R}^{d+1}$ with $w^\top \tilde x_i = y_i$ for every $i$, and the hyperplane realizes the labeling.

No set of $d + 2$ inputs is shattered: by Radon's theorem, any $d + 2$ points in $\mathbb{R}^d$ can be split into two non-empty parts whose convex hulls intersect. The labeling that gives one part $+1$ and the other $-1$ cannot be realized, because a hyperplane that assigns opposite signs to the two parts separates their convex hulls strictly, and intersecting convex hulls admit no strict separation.

## Remarks

- The source writes the input dimension as `n`; here it is $d$.
- The class of affine hyperplanes is not the [[Linear predictor]] itself, which has no offset; it is the linear predictor on the inputs with a constant coordinate appended, which the definition of the linear predictor gives as its way of including a constant.
- Here the number of parameters, $d + 1$, equals the VC dimension. That coincidence does not hold in general: the survey gives a class with one parameter and infinite VC dimension, so the number of parameters is not the capacity.
