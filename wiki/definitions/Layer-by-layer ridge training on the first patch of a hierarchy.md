---
type: definition
kind: procedure
axis: [algorithm, objective]
summary: Training of a deep convolutional network one layer at a time from the input up. Each layer learns by ridge regression, on fresh samples, to predict the label from the first patch it reads, and is then fixed.
source: "[[ren2026provable]]"
locator: "Section 2.3, Eq. (3)"
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Take a [[Convolutional network matched to the tree of a random hierarchy model]] and train its matrices $W^{(1)}, \dots, W^{(L)}$ in this order. When layer $l$ is trained, the layers below it are fixed and the layers above it are ignored. Draw $N_l$ fresh samples, write $e_{y_i}$ for the one-hot vector of the label of sample $i$, and let $\Phi_i$ be the random features of the first patch that layer $l$ reads on that sample. The loss of the layer is

$$\frac{1}{2 N_l} \sum_{i=1}^{N_l} \bigl\lVert e_{y_i} - W^{(l)} \Phi_i \bigr\rVert^2 + \frac{\lambda}{2} \bigl\lVert W^{(l)} \bigr\rVert_{\mathrm{F}}^2 ,$$

and it is minimized by gradient descent from $W^{(l)} = 0$ for a fixed number of steps. Then the layer is fixed and applied to all patches, and the next one is trained.

> [!notation]
> - $N_l$ — the number of fresh samples that are used to train layer $l$.
> - $e_{y_i}$ — the one-hot vector of the label of sample $i$.
> - $\Phi_i$ — the random features of the first patch that the layer reads on sample $i$.
> - $\mathrm{F}$ — the label of the Frobenius norm, $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
We train our learner network (1)–(2) layerwise using (empirical) gradient descent. The algorithm proceeds in $L$ stages, from stage $L$ down to stage $1$. [...] Namely, we train the $l$th level of the network to predict the label based on the first patch at level $l$.
```

## Remarks

- For a fixed layer the problem is ridge regression, which is convex. The depth enters only through the features that the layers below provide.
- A layer never receives a gradient through the layers above it. The source describes this as if the output of the layer had a direct connection to the prediction while it is trained.
- [[Layer-wise gradient descent]] is a different procedure. It trains the two layers of a shallow network one after the other.
