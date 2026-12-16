---
type: result
summary: On seven classification benchmarks the source reports its hierarchical k-GNN is on par with the graph kernels and that the 1-2-3-GNN beats the 1-GNN on all seven; on QM9 every hierarchical variant beats it on eleven of twelve targets.
rigor: empirical
provenance: published
source: "[[morris2019weisfeiler]]"
locator: "Experimental Study, Tables 1 and 2"
unreported: [data, target, initialization, objective, algorithm]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On the seven graph classification benchmarks of the graph-kernel literature the source reports that its hierarchical $k$-GNN is on par with the kernels despite the small dataset sizes, and that the $1$-$2$-$3$-GNN outperforms the $1$-GNN baseline on all seven, the $1$-GNN being the overall weakest of the methods across all tasks; the source writes "significantly" but reports no significance test behind the comparison. On the twelve regression targets of the QM9 dataset (133,385 small molecules), every hierarchical variant beats the $1$-GNN baseline on eleven of the twelve targets, and the best hierarchical model lowers the mean absolute error by $54.45\%$ on average over the twelve. Optimizing the parameters of the aggregation function rather than leaving them random brings slight gains on two of the three classification datasets and none on the third, the Proteins benchmark. The source attributes why optimizing the aggregation gains so little — to the one-hot encoded node labels, which it says let the GNN gather enough information out of a node's neighborhood even when this aggregation is not learned.

```quote
In the following we answer questions Q1 to Q3. Table 1 shows the results for comparison with the kernel methods on the graph classification benchmark datasets. 
[...]
We also find that the 1-2-3-GNN significantly outperforms the 1-GNN on all seven datasets (answering Q2), with the 1-GNN being the overall weakest method across all tasks.
[...]
We can further see that optimizing the parameters of the aggregation function only leads to slight performance gains on two out of three datasets, and that no optimization even achieves better results on the Proteins benchmark dataset (answering Q3). We contribute this effect to the one-hot encoded node labels, which allow the GNN to gather enough information out of the neighborhood of a node, even when this aggregation is not learned.
[...]
Table 2 shows the results for the Qm9 dataset. On eleven out of twelve targets all of our hierarchical variants beat the $1$-GNN baseline, 
[...]
Across twelve graph regression tasks from the QM9 benchmark, we find that our hierarchical model reduces the mean absolute error by 54.45% on average. 
```

## Method

The source reports this in its Experimental Study section, Tables 1 and 2, and the $54.45\%$ figure in its introduction. Classification: 10-fold cross-validation on the seven kernel-benchmark datasets, 10% of each training fold as validation, LIB-SVM C-SVM with the regularization parameter tuned over $\{10^{-3}, \ldots, 10^{3}\}$; three layers for the 1-GNN, two for the (local) 2-GNN and 3-GNN, hidden dimension 64, Adam with initial learning rate $10^{-2}$ and adaptive decay to $10^{-5}$, 100 epochs, dropout $0.5$, global average pooling per order concatenated into a three-layer MLP. Regression: QM9, with the splits of the MoleculeNet benchmark the source follows, 200 epochs, mean squared error.

## Remarks

The finding is an observation on these datasets at these sizes: the paper's theory says $k$-GNNs are strictly more powerful than $1$-GNNs, and its abstract says its experimental evaluation confirms that finding and that higher-order information is useful. The source reports no experiment on whether a training run finds that advantage. The $k$-GNN models have more parameters than the $1$-GNN (two extra layers per $k$), and the source reports that extending the $1$-GNN to match the parameter count did not improve any experiment. On the QM9 regression targets the source reports that the additional structural information the $k$-GNN layers extract does not serve all tasks equally, which leads to huge differences in the gains across the targets. The source writes the model names of Table 1 with a lower-case second part, "$1$-Gnn", "$1$-$2$-$3$-Gnn" and "$1$-$2$-$3$-Gnn No Tuning" for the version whose aggregation parameters are not optimized, and its Table 2 reports the mean absolute error of the four models, with the far-right column giving the relative improvement of the best $k$-GNN model over the $1$-GNN baseline on each of the twelve targets; the $54.45\%$ figure the source states in its introduction is the mean of that column over the twelve, the target with no gain counted as no improvement.
