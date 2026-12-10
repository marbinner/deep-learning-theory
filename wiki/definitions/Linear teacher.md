---
type: definition
kind: object
axis: target
summary: A fixed linear classifier whose probability of the label one, the logistic of its margin, provides the soft labels of a transfer set.
source: "[[phuong2021towards]]"
locator: "Section 3"
review: draft
---

A **linear teacher** is a fixed classifier $h^\star$ on $\mathbb{R}^d$ with labels in $\{0, 1\}$,

$$h^\star(x) = \mathbf{1}\{w^{\star\top} x \ge 0\} ,$$

for a weight vector $w^\star \in \mathbb{R}^d$ that is not zero. Its *soft label* on an input $x$ is the probability that it gives to the label one,

$$\operatorname{logistic}(w^{\star\top} x) = \frac{1}{1 + \mathrm{e}^{-w^{\star\top} x}} ,$$

and a transfer set for distillation from this teacher pairs each input with that number instead of with a hard label.

```quote
The teacher $h^{*}:\mathcal{X}\to\mathcal{Y}$ is a fixed linear classifier, i.e. $h^{*}(\mathbf{x})=\mathds{1}{\left\{\mathbf{w}_{*}^{\intercal}\mathbf{x}\geq 0\right\}}$ for some $\mathbf{w}_{*}\in\mathbb{R}^{d}\setminus{\left\{\mathbf{0}\right\}}$, where $\mathds{1}{\left\{.\right\}}$ returns 1 if the argument is true and 0 otherwise. [...] soft labels $y_{i}=\sigma(\mathbf{w}_{*}^{\intercal}\mathbf{x}_{i})$ provided by the teacher, where $\sigma$ is the sigmoid function, $\sigma(x)=1/(1+\exp(-x))$.
```

> [!notation]
> - $h^\star$ — the teacher, a fixed linear classifier.
> - $\operatorname{logistic}$ — the logistic function, which maps a real number to a probability between zero and one.

## Remarks

- The source writes the teacher's weight vector as `w_*` and its sigmoid as `\sigma`; the wiki's $\sigma$ is a standard deviation, so the logistic is written as a function of its own.
- The definition fixes how the labels of the transfer set arise and nothing about the student. A student that is also a linear classifier is a [[linear predictor]].
