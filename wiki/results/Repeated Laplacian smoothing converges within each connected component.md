---
type: result
summary: "Without bipartite components, repeated Laplacian smoothing converges to a combination of the component indicators: equal within a component in the row-normalized case, scaled by the inverse square root of the degree in the symmetric one."
rigor: proved
kind: theorem
provenance: published
source: "[[li2018deeper]]"
locator: "Theorem 1"
assumes: ["[[Semi-supervised node classification on a graph]]", "[[A graph without bipartite components]]", "[[Symmetric Laplacian smoothing]]", "[[Depth to infinity]]"]
independent-of: [initialization, objective, algorithm]
shows: ["[[Oversmoothing (definition)]]"]
review: draft
---

Let the graph of a [[Semi-supervised node classification on a graph]] have $J$ nodes, $M$ connected components and no [[A graph without bipartite components|bipartite component]], and let $\mathbf{1}^{(r)} \in \mathbb{R}^J$ be the indicator vector of the $r$-th connected component. Write $\hat{\mathbf{A}} = \tilde{\mathbf{D}}^{-1/2}\tilde{\mathbf{A}}\tilde{\mathbf{D}}^{-1/2}$ for the symmetrically normalized adjacency and $\mathbf{R} = \tilde{\mathbf{D}}^{-1}\tilde{\mathbf{A}}$ for the row-normalized one. Then for every signal $\mathbf{w} \in \mathbb{R}^J$ and every $\alpha \in (0, 1]$, repeated [[Symmetric Laplacian smoothing|Laplacian smoothing]] converges to a combination of the component indicators:

$$\lim_{Q \to \infty} \big((1-\alpha)I + \alpha\mathbf{R}\big)^Q \mathbf{w} = \big[\mathbf{1}^{(1)}, \dots, \mathbf{1}^{(M)}\big]\,\theta_1, \qquad \lim_{Q \to \infty} \big((1-\alpha)I + \alpha\hat{\mathbf{A}}\big)^Q \mathbf{w} = \tilde{\mathbf{D}}^{-1/2}\big[\mathbf{1}^{(1)}, \dots, \mathbf{1}^{(M)}\big]\,\theta_2,$$

for some $\theta_1, \theta_2 \in \mathbb{R}^M$. So the features of the nodes of one connected component all become the same in the row-normalized case, and all become proportional to the inverse square root of the node's degree in the symmetric case, whatever the input signal was: after enough layers the features carry only which component a node lies in and, in the symmetric case, its degree.

```quote
If a graph has no bipartite components, then for any $\mathbf{w}\in\mathbb{R}^{n}$, and $\alpha\in(0,1]$, $$\lim_{m\to+\infty}{(I-\alpha L_{rw})}^{m}\mathbf{w}=[\mathbf{1}^{(1)},\mathbf{1}^{(2)},\dots,\mathbf{1}^{(k)}]\theta_{1},$$ $$\lim_{m\to+\infty}{(I-\alpha L_{sym})}^{m}\mathbf{w}=D^{-\frac{1}{2}}[\mathbf{1}^{(1)},\mathbf{1}^{(2)},\dots,\mathbf{1}^{(k)}]\theta_{2},$$ where $\theta_{1}\in\mathbb{R}^{k},\theta_{2}\in\mathbb{R}^{k}$, i.e., they converge to a linear combination of $\{\mathbf{1}^{(i)}\}_{i=1}^{k}$ and $\{D^{-\frac{1}{2}}\mathbf{1}^{(i)}\}_{i=1}^{k}$ respectively.
```

> [!notation]
> - $J$ — the number of nodes of the graph.
> - $M$ — the number of connected components of the graph.
> - $\mathbf{1}^{(r)}$ — the indicator vector of the $r$-th connected component: its entry for a node is one if the node lies in the component and zero otherwise.
> - $\mathbf{R}$ — the row-normalized augmented adjacency, $\tilde{\mathbf{D}}^{-1}\tilde{\mathbf{A}}$.
> - $\hat{\mathbf{A}}$ — the augmented normalized adjacency, $\tilde{\mathbf{D}}^{-1/2}\tilde{\mathbf{A}}\tilde{\mathbf{D}}^{-1/2}$.
> - $\mathbf{w}$ — a signal on the graph: one value at every node.
> - $\alpha$ — the weight of the neighbours' features in one smoothing step, between zero and one.
> - $Q$ — the number of smoothing steps.
> - $\theta_1$, $\theta_2$ — the coefficients of the limit in the component indicators, one per component.

## Proof

The source proves it in its Section 3, after the statement, by diagonalizing the two normalized Laplacians ([[li2018deeper]], lines 231 to 236 of the arXiv rendering). The row-normalized and symmetrically normalized Laplacians have the same eigenvalues, and those of the eigenspace of eigenvalue zero are spanned by the component indicators and by the degree-normalized component indicators respectively. A graph without bipartite components has all its normalized-Laplacian eigenvalues in the interval from zero to two, so for $\alpha \in (0, 1]$ the one-step matrices above have all their eigenvalues in the interval from minus one to one and only the eigenvalue one has eigenvectors of modulus one. Repeated multiplication therefore leaves only the component of the signal in that eigenspace, which is the stated linear combination.

## Remarks

The theorem is about the linear smoothing operator and not about a trained network: it has no weights, no activation and no loss, and it says that the features become equal within a component, not that the accuracy of a classifier falls. The source reads the conclusion as the mechanism behind oversmoothing, and reports the drop in accuracy with depth separately, as an experiment on the karate club graph.

The source writes the one-step matrices as `(I - α L_rw)` and `(I - α L_sym)`, and the statement above uses their equal forms $(1-\alpha)I + \alpha\mathbf{R}$ and $(1-\alpha)I + \alpha\hat{\mathbf{A}}$, because $L$ is the number of layers in this wiki. The source writes the number of nodes as `n`, which this wiki reserves for the number of training samples, and writes the limit with the degree matrix `D` of the graph whose normalized Laplacian is taken; the statement above uses the $\mathbf{D}$ of [[Semi-supervised node classification on a graph]] for that matrix. The self-loop is added in the source's Eq. (3) before the smoothing, and the source observes that this removes every bipartite component from the graph, so the hypothesis holds for the graph the convolution sees whenever it holds for the input graph.