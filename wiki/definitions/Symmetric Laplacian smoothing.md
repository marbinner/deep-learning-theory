---
type: definition
kind: object
summary: "The layer operation that replaces each node's features by a degree-normalized weighted average of its own and its neighbours' features, which is the graph convolution of a GCN."
axis: architecture
source: "[[li2018deeper]]"
locator: "Section 3, Eqs. (8) to (10)"
architectures: ["[[Graph neural networks]]"]
review: draft
---

**Symmetric Laplacian smoothing** is the layer operation that replaces the feature vector of every node by a weighted average of its own feature vector and those of its neighbours, with the weight $\gamma$ on the neighbours, in the degree-normalized form that a graph convolutional network uses. For the feature matrix $\mathbf{X}$ of a [[Semi-supervised node classification on a graph]], it is

$$\hat{\mathbf{X}} = (1-\gamma)\,\mathbf{X} + \gamma\,\hat{\mathbf{A}}\,\mathbf{X}, \qquad \hat{\mathbf{A}} = \tilde{\mathbf{D}}^{-1/2}\tilde{\mathbf{A}}\tilde{\mathbf{D}}^{-1/2},$$

where $\tilde{\mathbf{A}}$ and $\tilde{\mathbf{D}}$ are the adjacency and degree matrices with a self-loop added at every node, and $0 < \gamma \le 1$. At $\gamma = 1$ the operation is $\hat{\mathbf{A}}\mathbf{X}$, the graph convolution of a GCN.

```quote
We can write the Laplacian smoothing in matrix form: $$\hat{Y}=X-\gamma\tilde{D}^{-1}\tilde{L}X=(I-\gamma\tilde{D}^{-1}\tilde{L})X,$$ [...] where $\tilde{L}=\tilde{D}-\tilde{A}$. By letting $\gamma=1$, i.e., only using the neighbors’ features, we have $\hat{Y}=\tilde{D}^{-1}\tilde{A}X$, which is the standard form of Laplacian smoothing. [...] we have $\hat{Y}=\tilde{D}^{-1/2}\tilde{A}\tilde{D}^{-1/2}X$, which is exactly the graph convolution in Eq. (8). We thus call the graph convolution a special form of Laplacian smoothing – symmetric Laplacian smoothing.
```

> [!notation]
> - $\hat{\mathbf{A}}$ — the augmented normalized adjacency, $\tilde{\mathbf{D}}^{-1/2}\tilde{\mathbf{A}}\tilde{\mathbf{D}}^{-1/2}$.
> - $\gamma$ — the weight of the neighbours' features in the smoothing, between zero and one.
> - $\hat{\mathbf{X}}$ — the feature matrix after one smoothing step.

## Remarks

The source writes the feature matrix as $X$, the smoothing parameter as $\gamma$, the result as `$\hat{Y}$`, and the normalized Laplacians as `L_rw` and `L_sym`; this wiki writes the feature matrix as $\mathbf{X}$ and writes the smoothing with the degree-normalized adjacency, because $L$ is the number of layers. The source's symmetric smoothing is `(I - γ L_sym)` applied to the feature matrix and its row-normalized one is `(I - γ L_rw)`; the identity `I - γ L_sym = (1 - γ) I + γ Â` is what the form above uses, and the row-normalized version replaces $\hat{\mathbf{A}}$ by the row-normalized adjacency $\tilde{\mathbf{D}}^{-1}\tilde{\mathbf{A}}$. The self-loop is part of the operation, not of the input graph: it makes every node its own neighbour and every component non-bipartite.

The operation is linear, has no parameters of its own and no activation; it is the part of a GCN layer that acts on the features before the learned map, and [[Repeated Laplacian smoothing converges within each connected component]] states what repeating it does.