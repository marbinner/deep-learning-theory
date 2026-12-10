---
type: definition
kind: quantity
aliases: [Covariance of the embedding]
summary: The covariance matrix of the embedding vectors of a batch, whose singular values measure how many directions of the embedding space the embeddings use.
source: "[[jing2022dimensional]]"
locator: "Equation 1"
uses: ["[[InfoNCE loss]]"]
review: draft
---

Let $z_1, \dots, z_n$ be the embedding vectors of $n$ examples, with mean $\bar{z} = \frac{1}{n}\sum_{i=1}^n z_i$. The **embedding covariance** is

$$C = \frac{1}{n} \sum_{i=1}^{n} (z_i - \bar{z})(z_i - \bar{z})^\top .$$

> [!notation]
> - $C$ — the covariance of the embedding vectors of the batch, in $\mathbb{R}^{m \times m}$ for embeddings of dimension $m$.
> - $\bar{z}$ — the mean of the embedding vectors.

```quote
We compute the covariance matrix $C\in\mathbb{R}^{d\times d}$ of the embedding layer (here $\bar{\textbf{z}}:=\sum_{i=1}^{N}\textbf{z}_{i}/N$ and $N$ is the total number of samples): [...] $$C=\frac{1}{N}\sum_{i=1}^{N}(\textbf{z}_{i}-\bar{\textbf{z}})(\textbf{z}_{i}-\bar{\textbf{z}})^{T}$$
```

## Remarks

- The source writes the number of examples as `N` and the embedding dimension as `d`; this wiki writes $n$ and $m$, because $d$ is the input dimension in this wiki.
- In the [[Linear contrastive embedding model|linear contrastive model]], $C = \frac{1}{n} W \bigl(\sum_i (x_i - \bar{x})(x_i - \bar{x})^\top\bigr) W^\top$, so the rank of $C$ is at most the rank of $W$; the same holds for the product $W_2 W_1$ in the [[Two-layer linear contrastive embedding model]].
- A number of singular values of $C$ that drop to zero is how the source measures [[Dimensional collapse]] (Figure 2 of [[jing2022dimensional]]).