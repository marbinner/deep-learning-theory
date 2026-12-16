---
type: result
summary: On connectivity, triangle-count and 4-cycle-count tasks with 50 or 100 nodes, shallow-wide transformers reach accuracy similar to deep-narrow ones at 100k parameters, with faster training and inference.
rigor: empirical
provenance: published
source: "[[yehudai2025depth]]"
locator: "Section 6.1 and Figures 2 and 4–8"
assumes: ["[[Node-adjacency tokenization]]", "[[Algorithmic reasoning tasks]]"]
unreported: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

On the graph tasks of connectivity, triangle count, and 4-cycle count with $50$ or $100$ nodes, transformers with about $100{,}000$ parameters divided into the depth-width pairs $(1,125)$, $(2,89)$, $(4,63)$, $(8,45)$, and $(10,40)$ have similar training loss and test accuracy or error across the pairs, while the shallower and wider models take significantly less training and inference time. The experiments use [[Node-adjacency tokenization|adjacency rows]] as input tokens, $100$ training epochs, and averages over $3$ random seeds (Section 6.1 and Appendix D).

```quote
We trained a transformer with a fixed amount of 100k parameters split between varying depth and width. We examine how the running time, loss, and generalization depend on the width and depth. We examine the following pairs of (depth, width): $(1,125),(2,89),(4,63),(8,45),(10,40)$. We train each model for $100$ epochs and examine the following: the total training time, the total inference time, the training loss and test performance (accuracy for classification and MAE for regression). We repeat this experiment with graph sizes 50 and 100. We report the averages over $3$ runs with random seeds. The hyper-parameters we tuned are provided in Appendix E.
[...]
The results for the connectivity task over $100$ nodes are presented in Figure 2. Additional results for the counting tasks and different graph sizes, present the same trends, and are provided in Appendix D due to space limitations. As shown in Figure 2 and Figure 2, the training loss and accuracy remain consistent across all depth and width configurations. However, Figure 2 reveals that shallow and wide transformers significantly reduce the total training and inference time compared to their deeper and narrower counterparts.
```

## Method

The source trains standard PyTorch transformer encoder layers with multi-head self-attention, feedforward network, layer normalization, and residual connections, with dropout $0.1$ and ReLU activations (Section 6 and Appendix E). The three datasets are synthetic: connectivity graphs are generated from several random graph models with balanced labels, and triangle-count and 4-cycle-count graphs come from the substructure counting dataset of Chen et al. (2020), with $5000$ graphs per configuration generated as Erdős–Rényi graphs with edge probability $0.1$ (Appendix E). For each of the graph sizes $50$ and $100$, the source trains the five depth-width pairs for $100$ epochs, measures training time, inference time, training loss, and test accuracy (classification) or mean absolute error (regression), and reports averages over $3$ runs. Learning rates were tuned in $\{10^{-4}, 5\cdot 10^{-5}\}$ and batch sizes in $\{32,64\}$ (Appendix E); the source does not state the optimizer or loss function in the experiment description.

## Remarks

- The fixed-parameter comparison holds the total parameter count at about $100{,}000$ and varies only the five listed depth-width pairs, on graphs with $50$ or $100$ nodes; the source does not test that comparison at larger parameter counts or on other tasks. Separately, Section 6.2 measures critical width for one-layer models on 4-cycle and triangle counting with graphs of $50$ to $400$ nodes and widths of $100$ to $800$, and Section 6.3 compares adjacency-row, edge-list, and Laplacian-eigenvector tokenizations on three OGB molecular datasets.
- The source says the speed advantage may be due to the ability of GPUs to parallelize computations across the width of the same layer but not across different layers (Section 6.1), but reports running times rather than a controlled measurement of that cause.
- The graphs are padded to the largest graph size in the dataset when their sizes vary, and the input vocabulary includes node features concatenated to adjacency rows (Appendix E).
