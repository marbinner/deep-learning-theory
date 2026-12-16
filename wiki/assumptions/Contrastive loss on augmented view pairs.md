---
type: assumption
summary: "Training minimizes the NT-Xent contrastive loss between two augmented views of each example and negative examples in a mini-batch."
axis: objective
source: "[[chen2021intriguing]]"
locator: "Section 2, Eq. (1)"
review: draft
---

Training minimizes the NT-Xent contrastive loss on pairs of augmented views $(i,j)$ of the same example and negative examples in a mini-batch: the normalized temperature-scaled cross-entropy loss that pulls the representations of the two views together and pushes apart those of other examples.

```quote
The common contrastive loss used in most recent work is based on cross entropy [15, 3, 4]. Following the notation in [13], the contrastive loss can be defined between two augmented views $(i,j)$ of the same example for a mini-batch of size of $n$, and can be written as the following.
[...]
where $\bm{z}_{i},\bm{z}_{j}$ are hidden representations of two augmented views of the same example; $\mathrm{sim}(\bm{u},\bm{v})=\bm{u}^{T}\bm{v}/(\|\bm{u}\|\|\bm{v}\|)$ is the cosine similarity between two vectors; $\tau$ is a temperature scalar and $\mathcal{MB}$ is a randomly sampled mini-batch consisting of augmented pairs of images.
```

## Remarks

The paper also studies a generalized contrastive loss with an alignment term and a distribution-matching term and reports the same qualitative feature suppression for variants and for other contrastive losses; the result note states the NT-Xent case.
