---
type: open-problem
summary: "Which added edges improve long-range prediction while preserving the ability to distinguish nearby neighborhoods?"
home: "[[Open problems]]"
prerequisites: ["[[Oversquashing]]", "[[Graph neural networks]]"]
status: open
review: draft
---

> [!open]
> Which sets of edges added to a graph improve the long-range prediction of a message-passing graph neural network while preserving the graph's locality — the graph-distance information that keeps nearby and distant neighborhoods distinct?

A [[Message-passing GNN|message-passing]] network of [[Graph neural networks]] updates each node from its neighbors, so on a graph whose receptive field branches, information from distant nodes must be compressed into fixed-size vectors and is lost: this is [[Oversquashing (definition)|over-squashing]] ([[alon2021bottleneck]]; [[topping2022understanding]]). Graph rewiring addresses it by replacing the input graph with one of altered connectivity on the same nodes. [[barbero2024locality]] states three desiderata for such a rewiring: reduce over-squashing, respect the locality of the graph, and preserve its sparsity. It classifies spatial rewirings as often meeting the first two but not sparsity, and spectral rewirings as meeting connectivity and sparsity at the expense of locality, and it proposes a locality-aware sequential rewiring, LASER ([[Locality-aware sequential rewiring]]). This page asks which added edges improve long-range prediction without losing the locality of the graph.

## The question

No source on this page states this question as a single conjecture, so the page writes no conjecture of its own. The hub asks it in one sentence: which added edges improve long-range prediction while preserving the ability to distinguish nearby neighborhoods?

1. **What the improvement is measured by.** A source may bound a connectivity quantity such as the Jacobian sensitivity between distant nodes ([[Locality-aware sequential rewiring improves the Jacobian sensitivity between distant nodes]]), or measure one such as the total effective resistance, or measure accuracy on a long-range task ([[LASER outperforms rewiring baselines on long-range graph benchmarks]]). A theorem about a graph-rewiring map and an observation on a benchmark are different kinds of answer.
2. **What locality is.** In the sense of [[barbero2024locality]], preserving locality means preserving some inductive bias afforded by the input graph, for example keeping distant nodes separate from closer ones in the network; the source uses the [[Graph-distance deviation of a rewiring|graph-distance deviation]] as a proxy for this and says so. Whether the ability to distinguish nearby neighborhoods is captured by that proxy, or needs another quantity, is not settled by the sources here.
3. **The setting.** The proofs on this page hold on restricted graphs — a graph with a single path between two nodes for Proposition A.1 of [[barbero2024locality]], and a [[Lollipop graph|lollipop graph]] for its Proposition A.2 — while the experiments are on named benchmark tasks ([[Peptides-func and Peptides-struct benchmarks]] and [[PCQM-Contact benchmark]]) with a fixed GCN backbone and tuned rewiring parameters.

## What is known

The starting point for why edges in the input graph can cause the failure is that a negatively curved edge makes the representations of many nodes two hops away depend only weakly on the feature at one endpoint. That is the curvature theorem of [[topping2022understanding]]:

![[Negatively curved edges cause over-squashing]]

The same source reports that a rewiring which adds an edge supporting the most negatively curved edge and removes one at the most positively curved edge improves node classification on nine datasets ([[Graph rewiring by curvature improves node classification and preserves the graph]]), which is the spatial approach discussed under "Approaches tried" below.

For locality-aware rewiring, the page uses the source's proxy and its stated procedure:

![[Graph-distance deviation of a rewiring]]

![[Locality-aware sequential rewiring]]

Two results of [[barbero2024locality]] state what LASER guarantees in restricted settings. The first is a lower bound on the expected Jacobian sensitivity between two nodes when LASER adds an edge to a node on the unique path between them, under the source's unit-norm weight assumption:

![[Locality-aware sequential rewiring improves the Jacobian sensitivity between distant nodes]]

The second compares LASER with a spectral rewiring on a lollipop graph, using the graph-distance deviation as the measure of locality:

![[A locality-aware rewiring has smaller graph-distance deviation than a spectral rewiring on a lollipop graph]]

The source also reports experiments. On the Peptides benchmarks, a sparse LASER decreases mean total effective resistance and preserves information in the graph-distance matrix better than the spectral rewiring it compares with:

![[LASER preserves graph distances better than spectral rewiring on the Peptides benchmarks]]

On the three Long Range Graph Benchmark tasks tested, with a fixed 5-layer GCN, LASER outperforms the rewiring baselines reported in the source's Table 2:

![[LASER outperforms rewiring baselines on long-range graph benchmarks]]

The source also reports that LASER attains the best mean rank over the six TUDatasets it evaluates, while warning that the small size, lack of node features and high variance of those datasets make that evaluation less conclusive ([[barbero2024locality]], Section 6 and Appendix B.2).

## What a solution would have to show

An answer would have to name a class of graphs and message-passing networks, a rule or family of added edges, and show all three desiderata of [[barbero2024locality]] at once.

- **Long-range prediction improves.** The source's theoretical statements bound a Jacobian sensitivity on a graph with a unique path or compare graph-distance deviations on a lollipop graph, not a prediction error on a general graph; its benchmark evidence is an observation on named tasks with a 5-layer GCN ([[Locality-aware sequential rewiring improves the Jacobian sensitivity between distant nodes]], [[A locality-aware rewiring has smaller graph-distance deviation than a spectral rewiring on a lollipop graph]], [[LASER outperforms rewiring baselines on long-range graph benchmarks]]). A general statement would have to reach beyond those graphs or report the improvement on a stated class of tasks.
- **Locality is preserved.** The source's proxy is the graph-distance deviation, and the source itself says that it treats it as a proxy for preserving the inductive bias of the input graph ([[barbero2024locality]], Section 5; [[Graph-distance deviation of a rewiring]]). A solution would have to say which distance-based quantity is preserved, or show directly that nearby neighborhoods remain distinguishable after the added edges.
- **Sparsity is preserved.** The third desideratum of [[barbero2024locality]] is that the rewiring approximately preserves sparsity, ideally adding a number of edges linear in the number of nodes. The source itself states that for many sparse graphs the model ends up adding a number of edges proportional to the number of nodes ([[barbero2024locality]], Section 5 and Appendix C.2); its measurements of added edges are reported for Peptides.

The source also says that it is always hard to pinpoint with certainty the reason for any performance improvement of a rewiring, including whether it can truly be credited to over-squashing and long-range interactions ([[barbero2024locality]], Section 7).

## Approaches tried

**Spatial and curvature-based rewiring.** The source's survey of spatial rewirings says that most add direct connections within a fixed radius or use attention over a dense graph, and that curvature-based methods add edges only among nodes at distance at most two ([[barbero2024locality]], Section 3). The source says these methods preserve some graph-distance information but can lose sparsity and risk over-smoothing, and that adding only a few local edges may fail to improve effective resistance significantly. The curvature approach of [[topping2022understanding]] is the instance in the wiki:

![[Graph rewiring by curvature improves node classification and preserves the graph]]

**Spectral rewiring.** The source describes spectral rewirings as choosing edges by a global spectral measure — the spectral gap or effective resistance — so that they add few edges and preserve sparsity, but the added edges typically connect very distant nodes, reducing the role of graph-distance locality ([[barbero2024locality]], Section 3). The lollipop result above is the source's controlled comparison of such a spectral rewiring with a single LASER snapshot ([[A locality-aware rewiring has smaller graph-distance deviation than a spectral rewiring on a lollipop graph]]).

**Locality-aware sequential rewiring.** [[barbero2024locality]] proposes sequential snapshots with a locality constraint and instantiates it as LASER ([[Locality-aware sequential rewiring]]), reporting the theoretical bounds and the benchmark and ablation results shown above. The source's own limitations and future work are that it considered only a simple instance of the framework, that alternative connectivity and locality measures — ideally feature-aware and differentiable — remain to be explored, and that the identification of graph rewiring with multi-relational and temporal GNNs raises questions such as the expressive power of a rewiring policy ([[barbero2024locality]], Section 7). [[barbero2024locality]] claims in its abstract that its framework satisfies all three desiderata; the wiki records for that claim only the two restricted propositions and the benchmark observations above, and the source itself says the reasons for any performance improvement of a rewiring are hard to pinpoint with certainty ([[barbero2024locality]], Section 7).
