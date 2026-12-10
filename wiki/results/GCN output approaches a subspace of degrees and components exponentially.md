---
type: result
summary: "For a GCN with ReLU activation, the distance of each layer's output to the degree-weighted component subspace shrinks by a factor of s times a spectral number, and falls exponentially when their product is below one."
rigor: proved
kind: theorem
provenance: published
source: "[[oono2020graph]]"
locator: "Theorem 2"
assumes: ["[[Semi-supervised node classification on a graph]]", "[[Rectified linear activation]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
shows: ["[[Oversmoothing (definition)]]"]
review: draft
---

Let the graph of a [[Semi-supervised node classification on a graph]] have $J$ nodes, $M$ connected components and adjacency matrix $\tilde{\mathbf{A}}$ with a self-loop at every node. Let a [[Graph neural networks|GCN]] without a readout update a feature matrix $\mathbf{H}^{(l)} \in \mathbb{R}^{J \times C}$ by

$$\mathbf{H}^{(l+1)} = \varphi\big(\hat{\mathbf{A}}\,\mathbf{H}^{(l)}\,W^{(l)}\big),$$

where $\hat{\mathbf{A}} = \tilde{\mathbf{D}}^{-1/2}\tilde{\mathbf{A}}\tilde{\mathbf{D}}^{-1/2}$ is the augmented normalized adjacency, $\varphi$ is the [[Rectified linear activation|rectified linear unit]], and $W^{(l)}$ are the weights of layer $l$. Let $\mathcal{M} \subset \mathbb{R}^{J \times C}$ be the subspace spanned by $\tilde{\mathbf{D}}^{1/2}\mathbf{1}^{(r)}$ over the component indicators $\mathbf{1}^{(r)}$ and all feature vectors, let $s_l$ be the largest singular value of $W^{(l)}$ and $s = \sup_l s_l$, and let $\nu$ be the largest absolute value of an eigenvalue of $\hat{\mathbf{A}}$ other than its eigenvalue one, which is smaller than one. Then for every initial feature matrix $\mathbf{H}^{(0)}$ and every layer $l$,

$$\operatorname{dist}_{\mathcal{M}}\big(\mathbf{H}^{(l)}\big) \le (s\nu)^l\, \operatorname{dist}_{\mathcal{M}}\big(\mathbf{H}^{(0)}\big).$$

In particular, if $s\nu < 1$ the distance falls exponentially with the number of layers, and the output approaches features that, within a connected component, differ only through the degree factor: two nodes of one component with the same degree carry the same feature vector in the limit.

```quote
For any initial value $X^{(0)}$, the output of $l$-th layer $X^{(l)}$ satisfies $d_{\mathcal{M}}(X^{(l)})\leq(s\lambda)^{l}d_{\mathcal{M}}(X^{(0)})$. In particular, $d_{\mathcal{M}}(X^{(l)})$ exponentially converges to $0$ when $s\lambda<1$.
```

> [!notation]
> - $J$ — the number of nodes of the graph.
> - $M$ — the number of connected components of the graph.
> - $C$ — the number of feature dimensions of a node.
> - $\mathbf{H}^{(l)}$ — the feature matrix at layer $l$.
> - $\hat{\mathbf{A}}$ — the augmented normalized adjacency, $\tilde{\mathbf{D}}^{-1/2}\tilde{\mathbf{A}}\tilde{\mathbf{D}}^{-1/2}$.
> - $\mathcal{M}$ — the invariant subspace of feature matrices spanned by the degree-weighted component indicators.
> - $\operatorname{dist}_{\mathcal{M}}(\mathbf{H})$ — the distance from $\mathbf{H}$ to $\mathcal{M}$, the smallest Frobenius norm of the difference between $\mathbf{H}$ and a matrix in $\mathcal{M}$.
> - $s$ — the supremum over the layers of the largest singular value of the layer's weights.
> - $\nu$ — the largest absolute eigenvalue of $\hat{\mathbf{A}}$ below its eigenvalue one, which is smaller than one.
> - $\mathbf{1}^{(r)}$ — the indicator vector of the $r$-th connected component: its entry for a node is one if the node lies in the component and zero otherwise.

## Proof

The source proves it in its Appendix, in two steps ([[oono2020graph]], Appendix A and Appendix B). Theorem 1 bounds the distance after one layer by $s_l \nu$ times the distance before it, through three lemmas: the normalization contracts the distance by $\nu$, multiplication by the weights by the largest singular value, and the rectified linear unit never increases the distance because the basis vectors of the component subspace are non-negative. Proposition 1 shows that the eigenvalues of $\hat{\mathbf{A}}$ are one with multiplicity $M$, with the degree-weighted component indicators as eigenvectors, and lie strictly inside the interval from minus one to one otherwise, so that $\nu < 1$. Multiplying the one-layer bound over the layers gives the stated inequality.

## Remarks

The bound is on the distance to $\mathcal{M}$, not on the accuracy of a classifier: it says that the output loses the information that tells apart two nodes of the same component and the same degree. The source reads this as information loss for node classification, and notes that $\mathcal{M}$ still carries the connected components and the node degrees. The result is stated for the rectified linear unit because its proof uses the unit as the projection onto the non-negative cone together with the non-negativity of the eigenvector of the largest eigenvalue; the source says that extending it to a sigmoid or a leaky rectified linear unit is far from trivial. It has no readout, so it does not apply directly to graph classification. The contraction needs $s\nu < 1$; if $s$ is above the threshold of one over the spectral number the bound does not force convergence, and the source proposes keeping the maximum singular value of the weights above that threshold.

The source writes the augmented normalized adjacency as `P`, the activation as `σ` and the number of feature channels as `C`; this wiki writes the matrix as $\hat{\mathbf{A}}$, the activation as $\varphi$ and the feature matrix at layer $l$ as $\mathbf{H}^{(l)}$. It writes the distance as `d_M` and the spectral number as `λ`; this wiki writes them $\operatorname{dist}_{\mathcal{M}}$ and $\nu$, because $d$ is the input dimension and $\lambda$ is the strength of a penalty. The theorem holds at every layer, so it names no condition on the regime; the number of layers is the variable of the bound, not a limit that the statement takes.