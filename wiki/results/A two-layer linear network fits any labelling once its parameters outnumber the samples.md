---
type: result
summary: A linear model with at least as many parameters as samples, and a design matrix of full rank, fits any labelling of the training inputs exactly.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2017understanding]]"
locator: "Section 5"
about: ["[[Memorization capacity]]"]
assumes: ["[[More parameters than samples]]", "[[Linear predictor]]"]
independent-of: [target, initialization, algorithm]
uses: ["[[Minimum-norm least squares estimator]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let $x_1, \dots, x_n$ be $n$ distinct points in $\mathbb{R}^d$ and $y \in \mathbb{R}^n$ any vector of labels, and let $X \in \mathbb{R}^{n \times d}$ be the matrix whose $i$-th row is $x_i^\top$. If $d \ge n$ and $X$ has rank $n$, then the system $Xw = y$ has a solution for every $y$, so a [[Linear predictor|linear predictor]] fits every labelling of the training inputs exactly; the empirical risk of any nonnegative loss that is zero when its argument equals the label is then minimized by solving this linear system.

```quote
If d ≥ n , then we can fit any labeling. [...] But is it then possible to generalize with such a rich model class and no explicit regularization? [...] Let X denote the n × d data matrix whose i -th row is x T i . If X has rank n , then the system of equations Xw = y has an infinite number of solutions regardless of the right hand side. We can find a global minimum in the ERM problem (2) by simply solving this linear system.
```

## Proof

The source states the result in Section 5 without a separate proof. With $d \ge n$ and $\operatorname{rank} X = n$, the map $w \mapsto Xw$ from $\mathbb{R}^d$ to $\mathbb{R}^n$ is onto, so $Xw = y$ has a solution for every $y$; the solution set is an affine subspace of dimension $d - n \ge 0$, which is infinite when $d > n$. Any nonnegative loss that is zero when its argument equals the label is then minimized at any such solution.

## Remarks

- The result is about representation, not about training: it says that a weight vector fitting the labelling exists, not that a training algorithm finds one. The [[Minimum-norm least squares estimator]] is one particular solution that an algorithm such as [[gradient descent (definition)|gradient descent]] from [[zero initialization]] reaches.
- The condition is on the sizes and the rank alone. It says nothing about how well the fitted predictor predicts on inputs outside the sample: with random labels the test error is at chance, which is the observation of [[Deep networks fit random labels]].
- This is the linear case that [[zhang2017understanding]] use to argue that a rich model class with no explicit regularization can still fit any data; the network case is [[Two-layer ReLU networks can represent any labelling of a finite sample]].
