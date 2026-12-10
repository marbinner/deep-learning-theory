---
type: result
summary: Stochastic Discrete Ricci Flow, a rewiring that targets the most negatively curved edges, improves semi-supervised node classification over the unrewired baseline on all nine tested datasets.
rigor: empirical
provenance: published
source: "[[topping2022understanding]]"
locator: "Section 5"
assumes: ["[[Message-passing GNN]]", "[[Semi-supervised node classification on a graph]]"]
shows: ["[[Oversquashing (definition)]]"]
unreported: [initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On nine semi-supervised node-classification datasets of diverse homophily, [[topping2022understanding]] rewire the input graph of a [[Message-passing GNN|message-passing]] GNN of [[Graph neural networks]] by Stochastic Discrete Ricci Flow (SDRF), which adds an edge supporting the most negatively curved edge and removes the most positively curved one. The source reports that SDRF improves over the unrewired baseline in every case, with the largest improvements on the low-homophily datasets, and that it matches or outperforms the diffusion-based rewiring of DIGL and the fully-adjacent last layer of [[alon2021bottleneck]] on most datasets; its own Table 2 shows that on Cornell, one of the low-homophily datasets, the gain over the unrewired graph is $1.9$ accuracy points while the fully-adjacent layer and DIGL do better there. The rewiring changes the graph far less than diffusion-based rewiring does: the degree distribution after SDRF is close to, or indistinguishable from, the original, whereas DIGL shifts it noticeably. The gain is read as a reduction of [[Oversquashing (definition)|over-squashing]], since SDRF targets the edges that [[Negatively curved edges cause over-squashing|negatively curved edges cause it]].

```quote
We see that SDRF improves upon the baseline in all cases, and that the largest improvements are seen on the low-homophily datasets. We also see that SDRF matches or outperforms DIGL and +FA on most datasets, supporting our argument that curvature-based rewiring is a viable candidate for improving GNN performance.
```

## Method

The source reports this in its Section 5 and Table 2. It runs semi-supervised node classification on nine datasets — Cornell, Texas and Wisconsin from WebKB, plus six more of diverse homophily — with a GCN base model, comparing the unrewired graph, the graph rewired by DIGL (personalized-PageRank diffusion), the graph rewired by SDRF, and the fully-adjacent last layer of [[alon2021bottleneck]]. Hyperparameters are fit by random search on a validation set and the test accuracy is reported with a $95\%$ confidence interval from bootstrapping. The amount of graph change is measured by the fraction of edges added and removed and by the Wasserstein distance between the degree distributions before and after rewiring.

## Remarks

The result is an observation on nine datasets with a GCN base model and per-dataset tuned hyperparameters, not a theorem: it says SDRF helped in these settings, which the source reads as evidence for curvature-based rewiring. The improvement over the baseline is consistent, but the comparison with DIGL and the fully-adjacent layer is a "matches or outperforms on most datasets", not a win on all. The curvature that SDRF uses is a property of the input graph alone, so the rewiring cannot see node features; the source names this as a limitation and leaves a feature-aware curvature to future work.