---
type: result
summary: A linear student trained on the soft labels of a linear teacher recovers the teacher's weight vector once the transfer set has at least $d$ inputs, and otherwise its projection onto that span.
rigor: proved
kind: theorem
provenance: published
source: "[[phuong2021towards]]"
locator: "Theorem 1"
assumes: ["[[Knowledge distillation (definition)]]", "[[Linear teacher]]", "[[Linear predictor]]", "[[Cross-entropy loss]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]", "[[Inputs with a density]]"]
independent-of: [regime]
about: ["[[Knowledge distillation]]"]
review: draft
---

Let the inputs be drawn from a distribution on $\mathbb{R}^d$ with [[inputs with a density|a density]], let the teacher be a [[Linear teacher|linear teacher]] with weight vector $w^\star \neq 0$, and let the student be a [[Linear predictor|linear predictor]] with weight vector $w$. The student is trained by [[knowledge distillation (definition)|distillation]]: it minimizes the [[cross-entropy loss]] against the teacher's soft labels over a transfer set of $n$ inputs drawn independently from the same distribution. It follows [[Gradient flow (definition)|gradient flow]] from $w_0 = 0$ ([[Zero initialization|zero initialization]]) for an infinite time.

Then, almost surely over the transfer set, $w_t \to \hat w$ as $t \to \infty$, where

$$\hat w = \begin{cases} w^\star, & n \geq d, \\ X^\top (X X^\top)^{-1} X w^\star, & n < d, \end{cases}$$

and $X \in \mathbb{R}^{n \times d}$ is the matrix of the transfer inputs, one to a row.

```quote
Assume the student is a directly parameterised linear classifier $(N=1)$ with weight vector initialised at zero, $\mathbf{w}(0)=\mathbf{0}$. Then, the student’s weight vector fulfills almost surely

$$\mathbf{w}(t)\to\hat{\mathbf{w}},$$

for $t\to\infty$, with

$$\hat{\mathbf{w}}=\left\{\begin{array}[]{cl}\mathbf{w}_{*},&\ n\geq d,\\
\mathbf{X}(\mathbf{X}^{\intercal}\mathbf{X})^{-1}\mathbf{X}^{\intercal}\mathbf{w}_{*},&\ n<d.\end{array}\right.$$
```

## Proof

In the source, Appendix B. The loss is convex, and on the sublevel set of the initial loss it is strongly convex along the span of the transfer inputs; the gradient flow therefore drives the loss to zero, and the distance to $\hat w$ is bounded by the loss. When $n \geq d$ the minimizer is unique almost surely, and when $n < d$ it is the only minimizer in the span of the inputs.

## Remarks

- The source writes the data matrix as `\mathbf{X}` with the $n$ samples as its columns, in $\mathbb{R}^{d \times n}$. The wiki's $X$ has one sample to a row, so the projection of $w^\star$ onto the span of the rows is $X^\top (X X^\top)^{-1} X w^\star$, a $d \times d$ matrix times a vector of $\mathbb{R}^d$.
- The source's `\mathbf{w}_*` is the wiki's $w^\star$.
- The source states the theorem for a directly parameterized linear classifier, its case `N=1`. Its Theorem 2 is the same statement for a deep linear student, under three conditions it calls technical: balanced weight matrices, an initialization small enough that its norm is bounded as the theorem states, and an initial loss below the loss at the origin.
- For $n \geq d$ the student recovers the teacher exactly, not merely in the limit of infinite data. For $n < d$ the gradient flow moves only within the span of the transfer inputs, so no solution outside it can be reached, and the projection is the closest point of the span to $w^\star$ in the Euclidean norm.
