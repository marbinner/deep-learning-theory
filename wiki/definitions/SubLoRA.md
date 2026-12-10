---
type: definition
kind: procedure
summary: A nonlinear parameterization of the weights of a language model for training and compression, which represents the update from a random initialization as a low-rank product applied to a projection into a random linear subspace.
source: "[[lotfi2024languagemodels]]"
locator: "Section 5, Equation (4)"
axis: algorithm
about: ["[[Non-vacuous generalization bounds at scale]]"]
review: draft
---

Let $\theta_0$ be a random initialization of the model parameters, $P$ a fixed projector into an $s$-dimensional random linear subspace of the parameter space (a Kronecker product of two orthogonalized Gaussian matrices, [[Random linear subspace training]]), and $c \in \mathbb{R}^s$ a vector of trainable parameters. **SubLoRA** parameterizes the model by

$$\theta = \theta_0 + \mathrm{LoRA}(Pc) ,$$

where $\mathrm{LoRA}(\cdot)$ unflattens the vector, forms the low-rank products on the weight matrices of the self-attention layers and of the last linear layer (the biases unchanged), and flattens the result. Only $c$ has to be represented to specify the model: $\theta_0$ and $P$ are fixed by the random initialization and the architecture, so the description length of the model is the description length of $c$, which after learned quantization and arithmetic coding is what enters the bound of [[The test loss of a language model is bounded by its empirical loss and its compressed size]].

```quote
In order to compress the model, we need only to represent the vector $w$ since $\theta_{0}$ and $P$ are chosen ahead of time and specified in the architecture via random initialization. [...] We apply LoRA only over the self-attention layer and the last linear layer weight matrices, meaning that other model parameters do not differ from their initialized values.
```

> [!notation]
> - $\mathrm{LoRA}$ — the low-rank adaptation map: the operation that writes the update of a weight matrix as a product of two low-rank matrices.
> - $s$ — the dimension of the subspace: the number of coordinates that are trained. Here $s$ is a dimension, not a subsample size.
> - $\rho$ — the rank of the low-rank products: the inner dimension of each product that represents the update of a weight matrix.

## Remarks

- The name combines low-rank adaptation (LoRA) with subspace training ([[lotfi2022compression]]); the paper finds the two complementary: LoRA alone gives vacuous bounds on the top-1 error, and subspace training alone achieves a higher empirical BPD than SubLoRA does.
- The paper pretrains GPT-2 models from scratch in this parameterization, so that the bound applies to a deterministically trained model; the generated text of a SubLoRA-pretrained model is often ungrammatical compared with a standardly pretrained model of the same size, which the paper lists as a limitation.
- The subspace dimension $s$ and the rank $\rho$ of the low-rank products are chosen by grid search, and their cost in bits is added to the description length of the model, which is equivalent to a union bound over the choices.