---
type: paper
title: "Feature Learning in $L_2$-regularized DNNs: Attraction/Repulsion and Sparsity"
authors: [Arthur Jacot, Eugene Golikov, Clément Hongler, Franck Gabriel]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2205.15809"
doi: "10.52202/068431-0490"
summary: "Rewrites the loss of a deep network with weight decay in terms of its hidden representations, and shows that the global minimum stops depending on the widths once they reach n(n+1)."
review: draft
---

## What it shows

- The $L_2$-regularized loss of a deep network can be written as a loss over the hidden representations of the training inputs, and for homogeneous activations as a loss over the pairs $(G^{(l)},A^{(l)})$ of Gram matrices of each hidden layer, before and after the activation (Section 2).
- **Proposition 7.** Let the activation be positively homogeneous and the penalty positive. As long as every hidden width is at least $n(n+1)$, the global minimum of the regularized loss does not depend on the widths. The same holds for the representation cost, the least squared norm of the weights that produces given outputs.
- **Lemma 10.** For a pair $(G,A)$ that some width can produce, let $r$ be the least number of units that produce it. Then $\operatorname{rank}G\le r\le n(n+1)$. The upper bound is Carathéodory's theorem for convex cones, applied to pairs of symmetric $n\times n$ matrices, a space of dimension $n(n+1)$.
- **Proposition 8 and Corollary 9.** The global minimum over all widths is reached by a network with given hidden widths if and only if some global minimizer has pairs of Gram matrices whose numbers $r$ are at most these widths.
- **Tightness of the order $n^2$** (Section 4.2, Propositions 13 and 14). For a two-layer ReLU network without biases and an even $n$ there is a data set, with outputs made from a complete bipartite graph, on which the minimizer needs $n^2/4$ units: exactly for the representation cost, and at least that many for a small penalty. The authors conclude that the order $n^2$ is tight "when it comes to data-agnostic bounds".
- For other data the number is much smaller. With scalar inputs and outputs, the global minimum of a two-layer ReLU network stops depending on the width at $4n$ units (Proposition 15). On 1,000 images of MNIST the plateau of the loss appears to start at a width of about 10 (Figure 2).

## Limits

- The statements are about minimizers of the regularized loss. They say nothing about the path of training, or about whether training finds the global minimum.
- The penalty and the homogeneity of the activation are used in the proofs.
- In the example for the tightness, $n$ units already reach a cost of $n^2+n$ against the optimum $n^2$ (Remark 23), so that the many units matter for the exact minimum only.
- What is said here was read in version 2 on arXiv, of October 2022: Sections 1 to 4 and Appendix D up to Remark 23.

> [!notation]
> - $G^{(l)}$, $A^{(l)}$ — the Gram matrices of the training inputs in layer $l$, before and after the activation; $G$ and $A$ are those of one layer.
> - $r$ — the least number of units that produce a given pair of Gram matrices.
