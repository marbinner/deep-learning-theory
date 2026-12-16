---
type: paper
title: "How does over-squashing affect the power of GNNs?"
authors: [Francesco Di Giovanni, T. Konstantin Rusch, Michael M. Bronstein, Andreea Deac, Marc Lackenby, Siddhartha Mishra, Petar Veličković]
year: 2024
venue: "Transactions on Machine Learning Research (TMLR)"
arxiv: "2306.03589"
url: "https://openreview.net/forum?id=KJRoQvRWNs"
summary: "Measures over-squashing by the second-order mixing an MPNN induces between two nodes, and proves upper bounds on it in the weights, the depth and the graph, with a depth lower bound in the commute time."
review: draft
---

## What it shows

- Defines the maximal mixing that a graph function induces between the features of two nodes through its second derivatives, and defines over-squashing of a pair of nodes as its reciprocal, so that over-squashing is measured against the mixing the task requires and not only against the sensitivity of a Jacobian (Definition 3.1, Definition 4.1, Definition 4.2).
- Theorem 3.2 bounds the mixing that a message-passing network of depth $m$ as in Eq. (2) induces between two nodes, by a sum over the layers of powers of the message-passing matrix weighted by the bounds on the activation, on the message function and on the weights; the readout is MAX, MEAN or SUM and the readout vector has unit norm. The bound depends on the model through the Lipschitz constant of the activation, the operator norms of the weights and the depth, and on the graph through the powers of the message-passing matrix.
- Theorem 4.3 gives the complementary statement at the smallest depth that produces any mixing at all, $m = \lceil r/2 \rceil$ with $r$ the distance: the operator norm of the weights must then be at least a quantity growing with the required mixing and shrinking with the number of paths of length $r$ between the two nodes. On a tree of arity $d$ this reads `w >= (d+1)(y(v,u)/(d+1))^(1/r)` in the source's own symbols, where `y(v,u)` is the mixing the task requires, so the capacity a long-range task needs is larger on a branching graph than on a path.
- Theorem 4.4 is the depth lower bound at bounded weights: if the network generates the mixing the task requires, then its number of layers is at least a multiple of the [[commute time of a random walk]] of the pair plus a term with the spectral gap, the degrees and the required mixing. Since the commute time can be of order $n^3$, the source reads this as an impossibility statement for networks of practical depth, and its Corollary 4.5 says that for any maximal depth and any commute time one can name the functions that the network cannot learn.
- On a [[Cut-edge|cut-edge]] the commute time of its endpoints is $2\lvert E \rvert$, and the source reads this as MPNNs needing a depth of order $\lvert E \rvert$ to generate enough mixing along a cut-edge for a pair of nodes at distance one; this is the [[A cut-edge forces a message-passing network to be as deep as the graph has edges]] note.
- Section 5 tests the theory on a synthetic task over 12K ZINC molecular graphs, where two node features carry the input and the target is their nonlinear mixing: the test error grows with the commute time of the pair at fixed depth, and falls with the depth at fixed commute time, for GCN, GIN, GraphSAGE and GatedGCN with MAX pooling.
- Section 6 and Appendix E extend the analysis to node-level tasks and argue that the first-order Jacobian cannot assess a graph-level task, which is why the mixing of the readout is the measure used.

> [!notation]
> - $r$ — the graph distance between the two nodes whose features are mixed; the source writes it `r`.
> - $\mathsf{w}$ — the bound on the operator norm of the aggregation weight matrix of Eq. (2); the source writes it upright and bold.
> - $\omega$ — the bound on the operator norm of the residual weight matrix of Eq. (2); the source writes it upright and bold.
> - $c_{\varphi}$ — the bound on the second derivative of the activation; the source writes it `c_{\sigma}`.
> - $\tau(v,u)$ — the [[commute time of a random walk]] between the two nodes.
> - $G$ — the graph on which the network runs; the source writes it upright and bold.
> - $v$, $u$ — the two nodes whose features are mixed; the source writes them in bold.
> - $\lvert E \rvert$ — the number of edges of $G$; the source writes it upright.
> - $\gamma$ — the square root of the ratio of the largest to the smallest degree of $G$; the source writes it `\gamma:=\sqrt{d_{\mathrm{max}}/d_{\mathrm{min}}}`.

## Limits

The bounds concern the class of Eq. (2) with a readout that is MAX, MEAN or SUM followed by one linear layer, and they hold for a fixed number of layers $m$: Theorem 3.2 bounds the mixing that a given depth produces, and Theorem 4.4 shows the depth needed can grow with the graph, but the source does not state a distance threshold that is uniform in $m$ and does not resolve the conjecture of [[A topology-dependent distance threshold for message-passing networks]]. The analysis needs the activation and the message function to be twice differentiable with bounded second derivatives, and it restricts to the symmetrically normalized message-passing matrix, extending to the row-normalized and unnormalized ones in Appendix D. The lower bound of Theorem 4.3 is stated at the minimal depth $m=\lceil r/2\rceil$ and for the mixing of a pair of nodes, and Theorem 4.4 bounds the depth from below only under the condition $\max\{\mathsf{w},\omega/\mathsf{w}+c_{1}\gamma+c_{2}\}\leq 1$ on the norms of the two weight matrices and on the constants of the message function, with $\gamma$ the square root of the ratio of the largest to the smallest degree; the spectral gap and the required mixing enter the bound itself, not its hypothesis. The experiments are synthetic: they control the commute time and the depth on ZINC molecular graphs with a target defined by the authors, not a real long-range benchmark, and they do not test a distance threshold.