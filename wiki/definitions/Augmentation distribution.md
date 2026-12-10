---
type: definition
kind: object
aliases: [Augmentation, Data augmentation]
summary: A map that turns an input into one or more further inputs of the same task, drawn from a distribution that may depend on the input; training on the originals and their transforms is training with augmentation.
axis: data
source: "[[chen2020group]]"
locator: "Section 3.1"
review: draft
---

A **data augmentation** is a map $g$ from the input space $\mathcal{X}$ to inputs of the same task, drawn at random from a distribution over such maps; the augmented training set is the original sample together with its transforms $(g(x_1), y_1), \dots, (g(x_n), y_n)$, with the labels kept. When the transforms form a group $G$ acting on $\mathcal{X}$ and the draw is from a distribution $\mathbb{Q}$ on $G$, the augmentation is *distribution preserving* when $g x$ has the same distribution as $x$ for every $g$.

```quote
Data augmentation is a widely used trick when training deep neural networks: in addition to the original data, properly transformed data are also added to the training set. [...] We show data augmentation is equivalent to an averaging operation over the orbits of a certain group that keeps the data distribution approximately invariant.
```

> [!notation]
> - $g$ — a transformation of the input space.
> - $G$ — a group of transformations of the input space $\mathcal{X}$: the transforms an augmentation may apply.
> - $\mathbb{Q}$ — the distribution over the group $G$ from which the transform applied to each input is drawn.
> - $\mathcal{A}(\cdot\mid x)$ — the distribution of augmented views of the input $x$.

## Remarks

- The source's framework takes the augmentation to be a group action: the transforms compose, the identity is among them and each has an inverse, so the orbit $Gx = \{gx : g \in G\}$ is well defined. In practice the transforms applied to images (flips, crops, rotations, color jitter) need not form a group, and the theory of [[chen2020group]] is exact only for group actions.
- A distribution-preserving augmentation leaves the data distribution unchanged: this is exact invariance in distribution, which [[Exact invariance in distribution]] states as a condition. An augmentation of real images is at best approximately distribution preserving, and [[Approximate invariance in Wasserstein distance]] measures how approximately.
- The contrastive literature uses "augmentation" for a distribution $\mathcal{A}(\cdot \mid x)$ of views of each input, not necessarily a group action; [[Disjoint augmentation distributions]] is a condition on such a distribution. An orbit under a group is an example of one, with $\mathcal{A}(\cdot\mid x)$ uniform on the orbit.
