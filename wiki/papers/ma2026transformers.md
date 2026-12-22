---
type: paper
title: "Transformers Provably Learn Graph Search: Training Dynamics and the Exponential Power of Depth"
authors: [Xutao Ma, Somayeh Sojoudi]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.13594"
summary: "Proves how many layers and how much width attention needs for depth-first search on graphs, and that gradient flow on two attention heads, from a symmetric start, learns the search and applies it to every graph of the same size."
review: draft
---

## What it shows

- Depth-first search on a directed graph is written as a sequence of tokens: the list of edges, the goal, the root, and then the moves of the search, including the steps back (Section 2).
- One attention layer needs a size (heads times embedding dimension times bits) that grows at least as the square of the number of vertices, to pick the next move on dense graphs. Two layers can do the whole search with a size that grows only a little faster than the number of vertices (Theorem 3.3, Corollary 3.4, Theorem 3.6).
- For every $L\ge3$ there is a transformer with $L$ layers that tests before each move whether a child can reach the goal within $2^{L-3}$ further steps (Theorem 3.8).
- Trains the four key-query matrices of the two heads of the second layer by gradient flow, with everything else fixed. The weights that treat all vertices alike are invariant (Proposition 4.1). From a start in this set, the heads learn forward moves and steps back, and the loss of the worst graph and search falls as a power of the training time, with a sharp exponent (Theorem 4.2).
- Observes in simulations that training on sampled relabellings leaves the invariant set early and comes back to it (Section 5, Appendix C.2).
- The authors say that they provide proofs of all theoretical results in the proof assistant Lean 4 (Abstract).

## Limits

- The theorem on training fixes the first layer, the value maps and the output map at the values of the construction. Only the key-query matrices of one layer are trained.
- The attention that is trained is linear, without a softmax.
- The training data are the relabellings of one search on one small graph, and the start lies in the invariant set, in a chosen order of the entries. Training from any other start is not analysed.
- The constants depend on the number of vertices. The result covers graphs of the size seen in training and no larger ones.
- The statement on depth is a construction. The paper proves no lower bound for networks with two or more layers, and it does not claim that longer look-ahead makes the search shorter in the worst case (Section 3.3, Appendix B.6).
