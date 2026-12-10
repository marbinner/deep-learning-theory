---
type: definition
kind: procedure
summary: Gradient descent that trains the first layer of a two-layer network for some steps on one dataset and then the output layer for some steps on an independent dataset.
axis: algorithm
source: "[[zhang2026neural]]"
locator: "Algorithm 1 and Section 2.2"
review: draft
---

**Layer-wise gradient descent** trains the two layers of a [[Two-layer network (definition)|two-layer network]] one after the other, each layer on a dataset of its own. Let the width $m$ be even. At initialization the output weights satisfy $a_j = -a_{m-j}$, the first-layer weights satisfy $w_j = w_{m-j}$ for $j \le m/2$, and the biases are zero, with the $a_j$ independent Rademacher variables and the $w_j$ independent draws from a sphere. Write $W^{(1)}$ for the matrix whose rows are $w_1, \dots, w_m$. The first stage runs $T_1$ steps of gradient descent with learning rate $\eta_1$ and weight decay $\lambda_1$ on $W^{(1)}$, on a dataset $D_1$; then the biases $b_j$ are drawn independently and uniformly from $[-3,3]$; and the second stage runs $T_2$ steps of gradient descent with learning rate $\eta_2$ and weight decay $\lambda_2$ on the output weights $a$, on an independent dataset $D_2$.

```quote
The network is trained via layer-wise gradient descent with sample splitting, a common approach in theoretical analysis such as [53, 45]. To start with, we generate two independent datasets $\mathcal{D}_{i}$ where $i=1,2$ and each consisting of $n$ independent samples. The training algorithm proceeds as follows. we first train ${\bm{W}}$ via gradient descent for $\mathrm{T}_{1}$ steps on the empirical loss $\widehat{\mathcal{L}}_{\mathcal{D}_{1}}({\bm{\Theta}})$, then reinitialize ${\bm{b}}$ and train $\bm{a}$ via gradient descent for $\mathrm{T}_{2}$ steps on the empirical loss $\widehat{\mathcal{L}}_{\mathcal{D}_{2}}({\bm{\Theta}})$.
```

> [!notation]
> - $T_1$ — the number of steps of the first stage, on the first layer.
> - $T_2$ — the number of steps of the second stage, on the output layer.
> - $D_1$ — the dataset on which the first layer is trained.
> - $D_2$ — the dataset on which the output layer is trained, independent of $D_1$.

## Remarks

- Sample splitting is part of the definition: the two stages see independent samples, which is what makes the output-layer fit analysable once the first layer is fixed.
- The weight decay is a ridge penalty on the layer being trained, written here as $\lambda_1$ and $\lambda_2$ because the source writes the decay with the letter `β`, which the result that uses this definition reserves for the exponent of a monomial approximation.
- The source's Algorithm 1 also takes a final step of the first stage with the learning rate multiplied by the inverse of the initialization radius, which is a detail of its proof and is left out of this definition.
- The case $T_1 = 1$ is close to the two-step scheme of [[Gradient descent on a two-layer network learns a low-degree polynomial target]]: one step on the first layer, then gradient descent on the output layer. The definition here allows any number of first-stage steps and splits the samples between the stages, and the source says its result recovers that one when $T_1 = 1$.
