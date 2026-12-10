---
type: definition
kind: object
aliases: [Linear contrastive model]
summary: A single linear layer that embeds an input and its augmented view, trained on the InfoNCE loss, the simplest setting in which contrastive learning can be analysed.
axis: architecture
source: "[[jing2022dimensional]]"
locator: "Section 4.1"
uses: ["[[InfoNCE loss]]"]
review: draft
---

A **linear contrastive embedding model** embeds an input $x \in \mathbb{R}^d$ by one linear layer of weights $W^{(1)} \in \mathbb{R}^{m \times d}$, so the embedding of $x$ is $z = W^{(1)} x$ and the embedding of its augmented view $x'$ is $z' = W^{(1)} x'$. The augmentation is additive noise. The layer is trained on the [[InfoNCE loss]] of the batch of examples and their augmented views, by [[Gradient descent (definition)|gradient descent]] without momentum or weight decay; the analysis below is in the limit of an infinitesimal learning rate, that is, by [[Gradient flow (definition)|gradient flow]].

```quote
We focus on a simple linear network setting. We denote the input vector as x and the augmentation is an additive noise. The network is a single linear layer with weight matrix is $W$. Hence, the embedding vector is $\textbf{z}=W\textbf{x}$. We focus on a typical contrastive loss, InfoNCE (van den Oord et al., 2018): [...] The model is trained with a basic stochastic gradient descent without momentum or weight decay.
```

## Remarks

- The source writes the embedding as `\textbf{z} = W\textbf{x}` and the weight matrix as `\textbf{W}` of size `d \times d`; this wiki writes $z = W^{(1)}x$ and $W^{(1)}$, and keeps the source's square shape in the toy experiments. The augmented view of $x$ is written $x'$, as in the wiki.
- The single linear layer is the setting of [[Strong augmentation makes the linear contrastive weight matrix singular]]; the [[Two-layer linear contrastive embedding model]] is its over-parametrized counterpart, in which the embedding is $W^{(2)} W^{(1)} x$ and the analysis gives the [[Weight matrices of a two-layer linear contrastive model align]] and [[Singular values of a two-layer linear contrastive model evolve at rates proportional to themselves]] results.
- The source reports that the single-layer setup of this note, trained by gradient flow, produces the toy-model spectrum of its Figure 3, and that the two-layer setup produces those of its Figures 5 and 6.