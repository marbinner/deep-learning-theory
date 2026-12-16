---
type: paper
title: "Depth-Width tradeoffs in Algorithmic Reasoning of Graph Tasks with Transformers"
authors: [Gilad Yehudai, Clayton Sanford, Maya Bechler-Speicher, Orr Fischer, Ran Gilad-Bachrach, Amir Globerson]
year: 2025
venue: "arXiv preprint arXiv:2503.01805"
arxiv: "2503.01805"
summary: Proves constant-depth transformers with linear width solve several graph tasks, gives matching lower bounds and near-quadratic conditional bounds, and compares shallow-wide with deep-narrow models at fixed parameter count.
review: draft
---

## What it shows

- A transformer with 2 self-attention layers and embedding dimension $O(N)$ solves the 1-vs-2 cycle problem on $N$-node graphs (Theorem 4.1), by stacking all $N$ edges into a single token and applying the MLP.
- If a transformer with embedding dimension $m$, depth $L$, bit precision $q$ (written `p` in the paper), $h$ heads per layer, and node-adjacency row tokens detects directed 2-cycles, then either $mqhL=\Omega(N)$ with residual connections or $mqh=\Omega(N)$ without them (Theorem 4.2). The proof reduces set disjointness to 2-cycle detection, so the lower bound is unconditional and is not evaded by logarithmic depth when width is sublinear.
- An $O(L)$-layer transformer with embedding dimension $O(N)$ outputs the $i$-th row of $A^L$ at token $i$ for a graph given by the rows of its adjacency matrix $A$ (Theorem 4.3), which yields a 2-layer linear-width transformer for directed 2-cycle detection.
- A single-layer transformer with embedding dimension $O(\Delta\log N)$ detects 2-cycles in graphs of maximum degree $\Delta$ (Theorem 4.4), optimal up to logarithmic factors.
- Conditional on Conjecture 2.4 of Sanford et al. 2024b (the 1-vs-2 cycle conjecture), Eulerian cycle verification on multigraphs with self loops cannot be solved with adjacency-matrix inputs and width $m=O(N^{2-\varepsilon})$ for any constant $\varepsilon>0$ unless the depth is $L=\Omega(\log N)$ (Theorem 5.1).
- A transformer with $O(1)$ self-attention layers and embedding dimension $O(N^{2-1/k})$ counts the occurrences of any fixed $k$-node subgraph in an $N$-node graph (Theorem 5.2).
- In experiments with about 100k parameters split among depth-width pairs $(1,125),(2,89),(4,63),(8,45),(10,40)$, on graphs with 50 or 100 nodes, three graph tasks and 100 epochs, shallow-wide models reach similar training loss and test accuracy or error as deep-narrow models while taking significantly less training and inference time (Section 6.1, Figures 2 and 4–8); for one-layer models on 4-cycle count and triangle count, the critical width grows roughly linearly with graph size up to 400 nodes (Section 6.2, Figure 3).

> [!notation]
> - $N$ — the number of nodes of the input graph; the source writes it `n`.
> - $q$ — the bit precision of the transformer; the source writes it `p`.
> - $h$ — the number of attention heads in each layer; the source writes it `H`.
> - $A$ — the adjacency matrix of the graph.
> - $\Delta$ — the maximum degree of the graph in Theorem 4.4.
> - $\varepsilon$ — a positive constant exponent (any $\varepsilon>0$ in Theorem 5.1; in the conjecture of Sanford et al. (2024a), $\varepsilon\in(0,1)$).

## Limits

- The theoretical model assumes an arbitrary per-token MLP (Section 3.1); the paper notes that the MLP size is at most polynomial in the number of nodes in its constructions.
- The 1-vs-2 cycle lower bound of Sanford et al. (2024a), and the Eulerian-cycle lower bound of Theorem 5.1, are conditional on the 1-vs-2 cycle conjecture; the unconditional 2-cycle lower bound of Theorem 4.2 relies specifically on node-adjacency row tokenization, as the paper notes (Section 4.2).
- The theoretical results assume $O(\log N)$ bit precision (Section 3.1) and idealize the MLP and positional encodings; Section 6.2's experimental width measurements are on small graphs and small one-layer models, and the tuning ranges for the learning rate and batch size are narrow (Appendix E).
- The experiments in Section 6.1 hold the total parameter count fixed at about 100k and vary only the listed depth-width pairs; they do not test whether the accuracy match persists at larger scales or other tasks.
- The paper does not claim that training finds its theoretical constructions.
