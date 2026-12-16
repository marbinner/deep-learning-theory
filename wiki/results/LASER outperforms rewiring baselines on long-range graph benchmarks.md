---
type: result
summary: On the Peptides-func, Peptides-struct and PCQM-Contact long-range tasks with a 5-layer GCN, LASER outperforms the curvature, spectral and other rewiring baselines reported.
rigor: empirical
provenance: published
source: "[[barbero2024locality]]"
locator: "Section 6 and Table 2"
assumes: ["[[Peptides-func and Peptides-struct benchmarks]]", "[[PCQM-Contact benchmark]]", "[[Locality-aware sequential rewiring]]"]
unreported: [initialization, objective, algorithm, regime]
about: ["[[Graph rewiring without loss of locality]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On the three Long Range Graph Benchmark tasks — [[Peptides-func and Peptides-struct benchmarks|Peptides-func, Peptides-struct]] and [[PCQM-Contact benchmark|PCQM-Contact]] — with a 5-layer [[Message-passing GNN|message-passing]] GCN of [[Graph neural networks]] as the underlying model and a hidden dimension chosen to respect the $500$k parameter budget, [[barbero2024locality]] reports in Table 2 that LASER outperforms all baselines on the three tasks, while the other rewiring baselines frequently perform worse than the standard GCN model. The baselines in the table are no rewiring, SDRF, GTR, FOSR and BORF. On Peptides-func LASER reaches a test average precision of $0.6440 \pm 0.0010$, against $0.5930 \pm 0.0023$ for the unrewired GCN; on Peptides-struct its test mean absolute error is $0.3043 \pm 0.0019$, against $0.3496 \pm 0.0013$; on PCQM-Contact its test mean reciprocal rank is $0.3275 \pm 0.0011$, against $0.3234 \pm 0.0006$.

```quote
In Table 2, we report the performance on the three tasks. LASER convincingly outperforms all baselines on the three tasks, while the other rewiring baselines frequently perform worse than the standard GCN model.
```

## Method

The source follows the experimental setting of the Long Range Graph Benchmark on Peptides ($15{,}535$ graphs) and PCQM-Contact ($529{,}434$ graphs), fixes the number of layers to $5$ and the hidden dimension to respect a $500$k parameter budget, and trains for $500$ epochs on Peptides and $200$ on PCQM-Contact (Section 6 and Appendix B.1). Performance is average precision for Peptides-func, mean absolute error for Peptides-struct and mean reciprocal rank for PCQM-Contact. For the baselines it tunes both a standard and a relational GCN, and for LASER it lightly tunes the number of snapshots in $\{2,3,4,5\}$ and the density in $\{1/10,1/4,1/2\}$ (Appendix B).

## Remarks

The result is an observation on three benchmarks with a fixed 5-layer GCN and tuned snapshots and density, not a theorem, and the source itself notes that it is hard to pinpoint whether an improvement is truly due to over-squashing and long-range interactions. On the smaller TUDatasets the source reports the best mean rank for LASER, but also warns that their small size, lack of node features and high variance make that evaluation less conclusive (Table 3 and Appendix B.2). The source's Table 2 reports BORF timing out on PCQM-Contact; this note records only the reported results and does not claim a comparison beyond the baselines tested.
