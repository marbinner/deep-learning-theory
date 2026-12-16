---
type: result
summary: In an ablation on the Peptides tasks with a 5-layer GCN, sparse LASER lowers mean total effective resistance and deviates less from the input graph-distance matrix than spectral rewiring.
rigor: empirical
provenance: published
source: "[[barbero2024locality]]"
locator: "Section 6, ablation studies, Figure 2, and Appendix C.4"
assumes: ["[[Peptides-func and Peptides-struct benchmarks]]", "[[Locality-aware sequential rewiring]]"]
unreported: [initialization, objective, algorithm, regime]
quantity: ["[[Graph-distance deviation of a rewiring]]"]
about: ["[[Graph rewiring without loss of locality]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On the [[Peptides-func and Peptides-struct benchmarks|Peptides benchmarks]], in the ablation of [[barbero2024locality]] with a [[Message-passing GNN|message-passing]] GCN of [[Graph neural networks]] and LASER snapshots from $2$ to $5$ at densities $\rho=0.1$ and $\rho=1$, compared with FOSR with $10$, $20$, $50$ and $100$ added edges, the source reports that sparse LASER decreases the mean total effective resistance consistently over increasing snapshots as well as other rewiring techniques, and that LASER with $\rho=0.1$ is better than dense spatial methods and surpasses spectral approaches at preserving information contained in the graph-distance matrix. The mean total effective resistance is reported as a proxy for [[Oversquashing (definition)|over-squashing]], and the locality is measured by the [[Graph-distance deviation of a rewiring|graph-distance deviation]].

```quote
We validate that the sparse LASER framework decreases the mean total effective resistance consistently over increasing snapshots as well as other rewiring techniques. Moreover, we find that LASER with $\rho=0.1$ is better than dense spatial methods and especially surpasses spectral approaches at preserving information contained in the distance matrix.
```

## Method

The source runs the ablation on the Peptides task with the underlying model fixed to a 5-layer GCN and a hidden dimension respecting a $500$k parameter budget, as in the LRGB experiments of Section 6 (Appendix B). It varies the number of LASER snapshots from $2$ to $5$ with $\rho \in \{0.1, 1\}$ and varies the number of edge additions of FOSR over $\{10, 20, 50, 100\}$. Connectivity is measured by the mean total effective resistance, and locality by the Frobenius norm of the difference between the original and rewired graph-distance matrices. The source reports the results in Figure 2 and Appendix C.4.

## Remarks

The statement is an observation on one benchmark with a 5-layer GCN and tuned snapshots and density; the source notes that effective resistance is a proxy for over-squashing and that distance-matrix preservation is a proxy for locality. It is a comparison between sparsity regimes, not a theorem: LASER adds a fraction $\rho$ of the distance-$s+1$ edges at each snapshot while FOSR adds a fixed number of edges. The source says the aim of the ablation is to test how well the rewirings improve connectivity while respecting locality, and that in the source's experiment LASER with $\rho=0.1$ is better than dense spatial methods and especially surpasses spectral approaches at preserving distance-matrix information.
