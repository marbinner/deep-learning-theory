---
type: result
summary: On 28 MTEB tasks, training INSTRUCTOR-large with Data-CUBE, which orders tasks by a pairwise representation-similarity traveling-salesman objective, reaches the highest average STS score and improves over its backbone.
rigor: empirical
provenance: published
source: "[[min2024data]]"
locator: "Section 5.3, Tables 1 and 2; Section 5.4.1, Table 3"
about: ["[[Dependence on task order]]"]
assumes: ["[[MEDI instruction-based sentence-pair dataset]]", "[[Multi-task in-batch contrastive loss with task instructions]]", "[[Initialization from the INSTRUCTOR-large checkpoint]]", "[[AdamW]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Training INSTRUCTOR-large on the [[MEDI instruction-based sentence-pair dataset|MEDI dataset]] with Data-CUBE, which orders tasks by a traveling-salesman objective on pairwise representation-similarity risks and orders instances within each task from easy to difficult, produces the highest average performance across STS tasks among the compared sentence representation models and improves over the INSTRUCTOR backbone on all STS tasks, with average gains on reranking, clustering and pair classification as well. The source reports that ablating the task-level curriculum while keeping the instance-level curriculum reduces the average STS score from 84.41 to 83.94, and ablating the instance-level curriculum while keeping the task-level curriculum gives the same average of 83.94, against 83.42 without either (Table 3). The objective is the [[Multi-task in-batch contrastive loss with task instructions|multi-task in-batch contrastive loss]], and training starts from [[Initialization from the INSTRUCTOR-large checkpoint|the INSTRUCTOR-large checkpoint]] and uses [[AdamW]].

```quote
Among all the compared models, our method achieves the highest average performance across STS tasks. [...] When compared to our backbone model (i.e., INSTRUCTOR), our method significantly improves the performance on all STS tasks. [...] This implies that our approach plays a significant role in reducing the interference among tasks, which enhances not only the performance in specific tasks but also the overall versatility.
```

## Method

Empirical. The source trains from the INSTRUCTOR-large checkpoint (335 million parameters) on the MEDI dataset of 330 sub-datasets and about 1.4 million instances, with batch size 64, learning rate $2\times10^{-5}$, warmup ratio 0.1 and AdamW; the task order is a simulated-annealing solution of the pairwise risk objective stopped at about two million steps (Section 5.1). Task representations are mean query representations from the pre-trained INSTRUCTOR model, and the risk between two tasks is proportional to the negative cosine similarity of their representations (Section 4.2.1). The instance-level curriculum sorts instances within each task by the positive-negative similarity gap (Section 4.3). Evaluation is on 28 downstream tasks in four categories of MTEB: ten STS tasks scored by Spearman correlation, four reranking tasks by mean average precision, eleven clustering tasks by v-measure and three pair classification tasks by accuracy (Section 5.2). The main results are compared with published sentence-representation models, including the INSTRUCTOR backbone; in the task-level ablation the task orders are randomly shuffled, and the vanilla baseline is INSTRUCTOR trained without additional operations (Sections 5.3 and 5.4.1).

## Remarks

- The task-level objective sums pairwise risks only over adjacent tasks, including the last and first, so its cost for an order ignores direct interactions between non-neighboring tasks (Section 3.2).
- The task similarity is a heuristic from a pre-trained representation model, not a measured effect of training one task after another.
- The source's task-level order is suboptimal and not compared with the optimal permutation.
