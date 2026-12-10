---
type: definition
kind: quantity
title: "Teacher-student generalisation error"
summary: The expected squared difference between the outputs of a student and those of its teacher on a fresh input.
source: "[[goldt2020dynamics]]"
locator: "Eq. (4)"
models: ["[[Teacher-student setup]]"]
review: draft
---

Let teacher $f^\star$ and student $f(\cdot;\theta)$ be trained on a sample labelled by the teacher. The **teacher-student generalisation error** is

$$\varepsilon(\theta) = \frac{1}{2}\mathbb{E}_x\left[\left(f(x;\theta) - f^\star(x)\right)^2\right],$$

where the expectation is over a fresh input from the distribution of the training inputs. The teacher is the noise-free function, so the additive label noise does not enter the error; the error is zero exactly when the student reproduces the teacher almost everywhere under the input distribution.

```quote
The key quantity in our approach is the generalisation error of the student with respect to the teacher: [...] where the angled brackets $\langle\cdot\rangle$ denote an average over the input distribution.
```

> [!notation]
> - $\varepsilon$ — the generalisation error of the student against the teacher; $\varepsilon(\theta)$ is its value at parameters $\theta$.

## Remarks

- The factor $1/2$ is a convention: with the squared loss, twice the error is the expected loss of the student on fresh data minus the variance of the label noise.
- The source writes the student output as `φ(x,\theta)` and the teacher output as `φ(x,\theta^*)`, and its `ε_g` is this quantity. Here the teacher is written as the target function $f^\star$ and the student as $f(\cdot;\theta)$, the symbols of the wiki.
- For a linear teacher and a linear student the error is half the squared distance between their weight vectors, because $\mathbb{E}_x[(w^\top x - {w^\star}^\top x)^2] = \lVert w - w^\star \rVert^2$ when the inputs have covariance $I_d$. A nonlinear teacher makes the error a function of the student's parameters that is not a distance in weight space.

## See also

- [[Out-of-sample prediction risk]] — the same kind of quantity for a linear predictor and a linear target, measured against the true coefficient vector.
- [[Zero-one risk]] — the error measured by a classification decision rather than by a squared difference.
