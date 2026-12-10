---
type: result
summary: On a linearly separable sequence, the perceptron algorithm makes at most the squared bound on the inputs over the squared margin mistakes, however long the sequence is.
rigor: proved
kind: theorem
provenance: published
source: "[[orabona2019online]]"
locator: "Theorem 8.2 and Section 8.2"
models: ["[[Perceptron]]"]
assumes: ["[[Linearly separable data]]", "[[Perceptron (definition)]]", "[[Perceptron algorithm (definition)]]"]
independent-of: [objective, regime]
quantity: ["[[Number of mistakes]]"]
review: draft
---

Let $(x_t, y_t)$ for $t = 1, \dots, T$ be a sequence of labelled inputs with $y_t \in \{-1, 1\}$ and $\lVert x_t \rVert \le r$ for every $t$, and suppose the sequence is [[linearly separable data|linearly separable]]: some weight vector separates the two classes. Scaling that vector gives a $u$ with $y_t u^\top x_t \ge 1$ for every $t$. Then the [[Perceptron algorithm (definition)|perceptron algorithm]] makes at most

$$r^2 \lVert u \rVert^2$$

[[Number of mistakes|mistakes]] in $T$ rounds, and in particular a finite number of them however long the sequence is.

```quote
If there exists a $\boldsymbol{u}\in\mathbb{R}^{d}$ such that $\sum_{t=1}^{T}\ell_{q}(\langle\boldsymbol{z}_{t},\boldsymbol{u}\rangle,y_{t})=0$, then the Perceptron algorithm makes a finite number of mistakes upper bounded by $R^{2}\|\boldsymbol{u}\|^{2}_{2}$, by choosing $q=1$. In case that are many $\boldsymbol{u}$ that achieves $\sum_{t=1}^{T}\ell_{q}(\langle\boldsymbol{z}_{t},\boldsymbol{u}\rangle,y_{t})=0$ we have that the finite number of mistakes is bounded the norm of the smallest $\boldsymbol{u}$ among them.
```

> [!notation]
> - $r$ — the largest Euclidean norm of an input in the sequence.
> - $u$ — a weight vector that gives every example a margin of at least one.
> - $T$ — the number of rounds of the algorithm.

## Proof

The source proves the general bound of its Theorem 8.2, of which this is the case `q=1` with zero cumulative hinge loss, by writing the perceptron as online subgradient descent with a fixed step size on the linear losses built from the misclassified inputs, and telescoping the regret inequality; the step size cancels because the predictions depend only on signs (Section 8.2). The number of mistakes is then bounded by $r^2 \lVert u \rVert^2$ for the competitor of smallest norm.

## Remarks

- The source writes the bound on the input norm as `R`, the inputs as `z_t` and the weight vector as `x_t`; this note writes them as $r$, $x_t$ and $w$, because the wiki reserves $R$ for the risk and $x$ for an input.
- In terms of the margin, the minimum distance between the points and the separating hyperplane, the norm of the smallest separating vector is the reciprocal of the margin and the bound reads $r^2$ divided by the square of the margin. The source says this explicitly: the distance of a sample from the hyperplane is $y_t u^\top x_t / \lVert u \rVert$, the zero cumulative hinge loss makes it at least $1/\lVert u \rVert$, and the norm of the smallest competitor is inversely proportional to that minimum distance (Section 8.2).
- The bound is worst case over sequences and holds for every number of rounds and every input dimension, which is why the note lists `regime` as a part of the setup the result does not depend on. It says nothing about a data distribution and nothing about the weight vector converging: it bounds the number of updates, not the distance to a separator.
- The theorem the source states is stronger: for every power of the hinge loss and every competitor, the number of mistakes minus the competitor's cumulative loss is bounded by a quantity that depends on the bound on the inputs, the norm of the competitor and that loss (Theorem 8.2). The note states the separable case because it is the one the model page uses.
