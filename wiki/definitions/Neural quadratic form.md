---
type: definition
kind: object
axis: architecture
summary: A model with exchangeable units whose output is a sum over the units of one quadratic form, plus a linear and a quadratic term in the sum of the units.
source: "[[ziyin2026neural]]"
locator: "Section 4, Eq. (20)"
models: ["[[Quadratic models of training]]"]
review: draft
---

Let a model have $m$ units with weights $w_1, \dots, w_m \in \mathbb{R}^q$, and set

$$\mu = \sum_{j=1}^{m} w_j , \qquad \Psi = \sum_{j=1}^{m} w_j w_j^\top .$$

The model is a **neural quadratic form** if its output is

$$f(x;\theta) = f(x;0) + a(x)^\top \mu + \mu^\top C(x) \, \mu + \operatorname{tr}\bigl(\Psi A(x)\bigr)$$

for a vector $a(x) \in \mathbb{R}^q$ and symmetric matrices $A(x), C(x) \in \mathbb{R}^{q \times q}$ that depend on the input and not on the weights. The output is unchanged when the units are permuted. The case $a = 0$, $C = 0$ is a sum over the units of the quadratic form $w_j^\top A(x) w_j$.

```quote
If we denote $M:=\sum_{i=1}^{d}w_{i}w_{i}^{\top}$ and $\mu:=\sum_{i=1}^{d}w_{i}$, we can write a general NQF as

$$f_{x}(W)=f_{x}(0)+g(x)^{\top}\mu+\mu^{\top}B(x)\mu+{\rm Tr}[MA(x)].$$ (20)
```

> [!notation]
> - $q$ — the number of trainable parameters of one unit.
> - $\mu$ — the sum of the weight vectors of the units.
> - $\Psi$ — the sum over the units of the outer product of the weight vector with itself, a $q \times q$ matrix.
> - $a(x)$ — the coefficient vector of the term that is linear in the weights.
> - $A(x)$ — the symmetric matrix of the quadratic form that is applied to each unit.
> - $C(x)$ — the symmetric matrix of the quadratic form in the sum of the units.

## Remarks

- A two-layer linear network is one: a unit has its input and its output weights as $w_j$, and $A(x)$ has the input in its off-diagonal blocks. The source lists phase retrieval and the diagonal linear network as further exact cases, and multilayer perceptrons, convolutions, attention and mixtures of experts as cases at small weights (its Table 1).
- "Quadratic" refers to the weights and not to the activation. A network with a quadratic activation and trainable output weights is cubic in its weights and is not of this form.
- The source calls the first moment `μ`, the second `M`, the width `d` and the number of parameters of a unit `p`.
