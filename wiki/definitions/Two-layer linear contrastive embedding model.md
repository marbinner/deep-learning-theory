---
type: definition
kind: object
aliases: [Two-layer linear contrastive model]
summary: Two linear layers without bias whose product embeds the input, the smallest over-parametrized contrastive model in which dimensional collapse appears without strong augmentation.
axis: architecture
source: "[[jing2022dimensional]]"
locator: "Section 5.1"
uses: ["[[InfoNCE loss]]", "[[Linear contrastive embedding model]]"]
review: draft
---

A **two-layer linear contrastive embedding model** embeds an input $x \in \mathbb{R}^d$ by the product of two linear layers without bias, $z = W^{(2)} W^{(1)} x$, with $W^{(1)}, W^{(2)} \in \mathbb{R}^{m \times d}$. The embedding is not normalized. The augmentation is additive noise, as in the [[Linear contrastive embedding model]]. The two layers are trained on the [[InfoNCE loss]] of the batch of examples and their augmented views by [[Stochastic gradient descent (definition)|stochastic gradient descent]] without momentum or weight decay; the analysis is by [[Gradient flow (definition)|gradient flow]].

```quote
we start with the simplest over-parametrized setting by choosing the network as a two-layer linear MLP without bias. The weight matrices of these two layers are denoted by $W_{1}\in\mathbb{R}^{d\times d}$ and $W_{2}\in\mathbb{R}^{d\times d}$. [...] The embedding vector from each branch is $\textbf{z}=W_{2}W_{1}\textbf{x}$, hence $\textbf{z}\in\mathbb{R}^{n}$. We do not normalize z. [...] The model is trained with a basic stochastic gradient descent without momentum or weight decay.
```

## Remarks

- The source writes the two weight matrices as `W_{1}` and `W_{2}`; this wiki writes them as the layer weights $W^{(1)}$ and $W^{(2)}$, and the product $W^{(2)} W^{(1)}$ is what maps the input to the embedding.
- The source calls the two-layer linear model with $W^{(1)}, W^{(2)} \in \mathbb{R}^{m \times d}$ the simplest over-parametrized setting; in its toy experiments both weight matrices are $16 \times 16$.
- The model is the setting of [[Weight matrices of a two-layer linear contrastive model align]], [[Singular values of a two-layer linear contrastive model evolve at rates proportional to themselves]] and [[Dimensional collapse occurs by implicit regularization in an over-parametrized two-layer linear contrastive model]].