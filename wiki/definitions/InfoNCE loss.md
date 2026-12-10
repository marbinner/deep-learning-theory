---
type: definition
kind: procedure
family: loss
aliases: [InfoNCE]
summary: The contrastive loss that pulls the embedding of an example towards the embedding of its augmented view and pushes it away from the embeddings of the other examples in the batch.
axis: objective
source: "[[jing2022dimensional]]"
locator: "Equation 2"
review: draft
---

The [[InfoNCE loss]] (InfoNCE) on a batch of $n$ examples, with embedding $z_i$ for the $i$-th example and $z'_i$ for its augmented view, is

$$\ell_{\mathrm{InfoNCE}} = -\sum_{i=1}^{n} \log \frac{\exp\bigl(-\lVert z_i - z'_i \rVert^2 / 2\bigr)}{\sum_{j \neq i} \exp\bigl(-\lVert z_i - z_j \rVert^2 / 2\bigr) + \exp\bigl(-\lVert z_i - z'_i \rVert^2 / 2\bigr)} .$$

> [!notation]
> - $\ell_{\mathrm{InfoNCE}}$ — the InfoNCE loss of the batch.
> - $z$ — the embedding of an example, a vector in $\mathbb{R}^m$; $z_i$ is that of the $i$-th example and $z'$ that of its augmented view.

```quote
We focus on a typical contrastive loss, InfoNCE (van den Oord et al., 2018): [...] where $\textbf{z}_{i}$ and $\textbf{z}_{i}^{\prime}$ are a pair of embedding vectors from the two branches, $\textbf{z}_{j}$ indicates the negative samples within the minibatch. [...] The model is trained with a basic stochastic gradient descent without momentum or weight decay.
```

## Remarks

- The loss is written for squared distances between embeddings; when all embeddings are normalized to unit vectors, the source replaces the distance of a pair by the inner product, and the same loss is used with cosine similarity.
- The numerator pulls together a positive pair; the denominator, summed over all negatives and the positive, pushes the embeddings of different examples apart.
- The source writes the batch size as `N` and the embedding as `\textbf{z}`; this wiki writes $n$ and $z$.