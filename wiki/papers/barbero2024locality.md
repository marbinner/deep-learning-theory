---
type: paper
title: "Locality-Aware Graph-Rewiring in GNNs"
authors: [Federico Barbero, Ameya Velingker, Amin Saberi, Michael M. Bronstein, Francesco Di Giovanni]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.01668"
summary: Identifies three desiderata for graph rewiring in message-passing GNNs — reduce over-squashing, preserve locality and preserve sparsity — and proposes Locality-Aware Sequential Rewiring (LASER).
review: draft
---

## What it shows

- Argues that an ideal graph-rewiring map should satisfy three desiderata: reduce over-squashing by increasing connectivity, preserve the locality of the input graph so that distant nodes stay separate in the network, and approximately preserve sparsity, ideally adding a number of edges linear in the number of nodes. It classifies existing methods as spatial — often satisfying (i) and (ii) but not (iii), such as curvature rewiring that only adds edges within distance two — or spectral — meeting (i) and (iii) but adding edges between very distant nodes and so failing (ii) (Section 3 and Table 1).
- Proposes a general paradigm of dynamic rewiring with local constraints: a sequence of graph snapshots in which edges are added according to a connectivity measure and constrained by a locality measure, with increasing intervals so that non-local edges appear only at later snapshots; it interprets the sequence as a multi-relational GNN and contrasts it with an instantaneous rewiring that must violate locality or sparsity to improve connectivity in one step (Section 4).
- Instantiates the paradigm as [[Locality-aware sequential rewiring|Locality-Aware SEquential Rewiring]] (LASER): at each snapshot it adds edges from each node to a fraction of the nodes at a fixed distance from it with the lowest connectivity score, where the score is the number of walks of length at most a chosen number (Section 5).
- Proves that LASER can improve the Jacobian sensitivity between distant nodes on a single path (Proposition 5.1, with an explicit unit-norm weight assumption in Proposition A.1), and that on a [[Lollipop graph|lollipop graph]] a single LASER snapshot with a suitably small density gives a [[Graph-distance deviation of a rewiring|graph-distance deviation]] no larger than a spectral rewiring that adds an edge between nodes of highest effective resistance (Proposition 5.2; Proposition A.2 in Appendix A).
- Reports that on the three Long Range Graph Benchmark tasks — [[Peptides-func and Peptides-struct benchmarks|Peptides-func and Peptides-struct]] and [[PCQM-Contact benchmark|PCQM-Contact]] — LASER outperforms the rewiring baselines tested (Table 2), that on the TUDatasets it attains the best mean rank over six datasets (Table 3), and that in an ablation on Peptides a sparse LASER decreases mean total effective resistance while preserving information in the graph-distance matrix better than spectral rewiring (Figure 2 and Appendix C.4).
- Reports that LASER works over different underlying MPNNs (GCN, GIN, GAT and GraphSAGE, Appendix C.3) and scales to a synthetic graph with 100k nodes and a million edges in 2 hours (Section 6 and Appendix D).

## Limits

The theoretical results are restricted: Proposition 5.1 assumes a single path of length r between the two nodes, that LASER adds an edge to a node on that path, and (in Proposition A.1) that all products of weight matrices have unit norm; Proposition 5.2 is for a lollipop graph, adds one spectral edge chosen by highest effective resistance, and chooses the density small as a function of the chain length to add few edges. The experiments on the LRGB tasks fix a 5-layer GCN with tuned snapshots and density, the TUDatasets are small and the source itself warns that their high variance and lack of node features make the evaluation less conclusive, and the source says it is hard to pinpoint with certainty whether an observed improvement is truly due to over-squashing and long-range interactions. The locality measure is the graph-distance deviation, a proxy for locality rather than a theorem about generalization or about distinguishing nearby neighborhoods.
