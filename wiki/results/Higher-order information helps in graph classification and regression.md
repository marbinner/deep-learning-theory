---
type: result
summary: On graph classification benchmarks and on QM9 regression, hierarchical k-GNNs that use higher-order structure match or beat graph kernels and 1-GNNs, confirming the theoretical advantage of higher-order message passing.
rigor: empirical
provenance: published
source: "[[morris2019weisfeiler]]"
locator: "Experimental Study, Tables 1 and 2"
assumes: ["[[Message-passing GNN]]"]
unreported: [data, target, initialization, objective, algorithm]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On seven graph classification benchmarks from the graph-kernel literature, the hierarchical $1$-$2$-$3$-GNN of [[morris2019weisfeiler]] significantly outperforms the $1$-GNN baseline on all seven, with the $1$-GNN the weakest method across all tasks, and is on par with the state-of-the-art graph kernels despite the small dataset sizes. On twelve regression targets of the QM9 dataset (133,385 small molecules), all hierarchical variants beat the $1$-GNN baseline on eleven of the twelve targets, reducing the mean absolute error by $54.45\%$ on average across the twelve. Optimizing the aggregation parameters instead of using random ones brings slight gains on two of three classification datasets and none on the third, which the source attributes to the one-hot encoded node labels carrying enough neighborhood information on their own.

## Method

The source reports this in its Experimental Study section, Tables 1 and 2. Classification: 10-fold cross-validation on seven kernel-benchmark datasets, 10% of each training fold as validation, LIB-SVM C-SVM with the regularization parameter tuned over $\{10^{-3}, \ldots, 10^{3}\}$; three layers for the 1-GNN, two for the (local) 2-GNN and 3-GNN, hidden dimension 64, Adam with initial learning rate $10^{-2}$ and adaptive decay to $10^{-5}$, 100 epochs, dropout $0.5$, global average pooling per order concatenated into a three-layer MLP. Regression: QM9 with the splits of Wu et al. 2018, 200 epochs, mean squared error.

## Remarks

The finding is an observation on these datasets at these sizes: it says the models as trained behaved as the theory suggests higher-order structure can help, not that any training run finds the advantage. The $k$-GNN models have more parameters than the $1$-GNN (two extra layers per $k$), and the source reports that extending the $1$-GNN to match the parameter count did not improve any experiment. The QM9 gains vary hugely across targets, so the higher-order information does not serve every task equally.
