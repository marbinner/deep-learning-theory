---
type: assumption
summary: Training on inputs perturbed by at most delta moves the learned function at any point by at most L0 times delta.
axis: algorithm
source: "[[xu2019whatchan]]"
locator: "Theorem 3.6, assumption a)"
review: draft
---

The learning algorithm $\mathcal{A}$ of the modules is stable under perturbations of the training inputs: when $F = \mathcal{A}(\{x_i, y_i\}_{i=1}^M)$ and $\hat{F} = \mathcal{A}(\{\hat{x}_i, y_i\}_{i=1}^M)$ are trained on the same labels with perturbed inputs, then for every $x$,

$$\lVert F(x) - \hat{F}(x) \rVert \le L_0 \cdot \max_i \lVert x_i - \hat{x}_i \rVert$$

for some constant $L_0$.

```quote
a) Algorithm stability. Let $\mathcal{A}$ be the learning algorithm for the $\mathcal{N}_{i}$'s. Suppose $f=\mathcal{A}(\left\{x_{i},y_{i}\right\}_{i=1}^{M})$, and $\hat{f}=\mathcal{A}(\left\{\hat{x}_{i},y_{i}\right\}_{i=1}^{M})$. For any $x$, $\|f(x)-\hat{f}(x)\|\leq L_{0}\cdot\max_{i}\|x_{i}-\hat{x}_{i}\|$, for some $L_{0}$.
```

> [!notation]
> - $L_0$ — the stability constant: the factor by which the largest perturbation of a training input bounds the change of the learned function anywhere.
> - $\mathcal{A}$ — the learning algorithm of the modules, as in [[Algorithmic alignment (definition)]].
> - $F$, $\hat{F}$ — the function the algorithm returns on the correct training inputs and on the perturbed ones.

## Remarks

- The condition bounds the change of the function the algorithm returns when its training inputs are perturbed, and not the change when one example is removed: it is a Lipschitz-type stability in the inputs, stronger in form than the uniform stability of [[Uniform stability]], which bounds the change of the loss in expectation over the algorithm when one example of the training set is replaced.
- It is what lets the proof of [[Better algorithmic alignment improves the sample complexity]] compare the function learned on perturbed intermediate inputs with the function learned on the correct ones, module by module.
- The source states it for the modules' learning algorithm in the sequential setting of its Theorem 3.6, and the constants $L_0$ and $L_1$ go into the $O(\varepsilon)$ and $O(\delta)$ of the conclusion (Section 3.2).