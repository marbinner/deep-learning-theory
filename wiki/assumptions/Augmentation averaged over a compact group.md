---
type: assumption
summary: "The network is trained on the average of the loss over all transformations of every example by a compact group, with the label transformed along with the input."
axis: data
source: "[[nordenfors2025optimization]]"
locator: "Section 2.2, Eq. (6)"
review: draft
---

A compact group $G$ acts on the inputs by $\varrho_0(g)$ and on the labels by $\varrho_L(g)$. The examples come from a distribution $\mathcal{D}$, which can be the uniform distribution on a training sample. The network is trained on the **group-averaged loss**

$$\mathcal{L}_G(\theta)=\int_G\mathbb{E}_{(x,y)\sim\mathcal{D}}\;\ell\bigl(f(\varrho_0(g)x;\theta),\,\varrho_L(g)y\bigr)\,\mathrm{d}g ,$$

where $\mathrm{d}g$ is the uniform (Haar) probability measure on the group.

```quote
To this end, we define a new distribution on $X\times Y$ by drawing samples $(x,y)$ from $\mathcal{D}$ and subsequently augmenting them by applying the action of a randomly drawn group element $g\in G$ on both data $x$ and label $y$. Training on this augmented distribution can be formulated as optimizing the augmented risk
```

> [!notation]
> - $G$ — the compact group whose transformations are averaged over.
> - $g$ — an element of $G$.
> - $\varrho_0(g)$ — the linear map by which $g$ acts on an input.
> - $\varrho_L(g)$ — the linear map by which $g$ acts on a label.

## Remarks

- For a finite group this is the training loss on the sample of [[Full data augmentation over a finite group]].
- If the distribution of the data is already symmetric, the average changes nothing: $\mathcal{L}_G$ is the plain expected loss.
- A run that draws one random transformation for each example sees $\mathcal{L}_G$ only on average ([[Random element of a compact group applied to every drawn example]]). The source calls its own setting an "infinite-augmentation limit" (Remark 2.4).
