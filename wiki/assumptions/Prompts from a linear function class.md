---
type: assumption
summary: In-context examples and the query are drawn from a linear function with isotropic Gaussian weight vector and isotropic Gaussian inputs.
axis: [data, target]
source: "[[garg2022what]]"
locator: "Section 3, prompt distribution"
models: ["[[Linear regression]]"]
review: draft
---

A prompt for in-context linear regression is built by drawing a weight vector $w \sim \mathcal{N}(0, I_d)$ and inputs $x_1, \dots, x_k, x_{\text{query}}$ independently from $\mathcal{N}(0, I_d)$, then setting $y_i = w^\top x_i$. The prompt is the sequence of the $k$ input-output pairs followed by the query input, and the target is $f^\star(x_{\text{query}}) = w^\top x_{\text{query}}$. The vectors $w$ and the in-context inputs are drawn independently. The same distribution generates the training prompts of the model and, in the basic setting, the prompts on which it is evaluated.

```quote
We sample $x_{1},\ldots,x_{k}$, $x_{\text{query}}$, and $w$ independently from the isotropic Gaussian distribution $N(0,I_{d})$.
We then compute each $y_{i}=w^{\top}x_{i}$ and construct the prompt as $P=(x_{1},\ y_{1},\ x_{2},\ y_{2},\ldots,\ x_{k},\ y_{k},\ x_{\text{query}})$.
```

> [!notation]
> - $x_{\text{query}}$ — the query input of a prompt: the input whose label is to be predicted.

## Remarks

- In the main experiments of [[garg2022what]] the dimension is $d = 20$ and evaluation uses up to $2d$ in-context examples; the capacity study of Section 6 also trains on $d \in \{10, 30, 40, 50\}$-dimensional problems.
- The assumption fixes a single function class. The same paper also trains models on sparse linear functions, decision trees and two-layer networks, for which the distribution over functions is different.
