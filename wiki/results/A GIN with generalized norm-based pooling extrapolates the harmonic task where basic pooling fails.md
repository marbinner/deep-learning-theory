---
type: result
summary: A one-layer GIN with GNP reaches test MAPE 0.9 to 14.7 on the harmonic task on 50 to 100 node graphs, while the best baseline reaches 11.9 to 1179.3.
rigor: empirical
provenance: published
source: "[[ko2021learning]]"
locator: "Section 4.2, Figure 1, Table 1 and Appendix B.1"
assumes: ["[[Harmonic task]]", "[[The graph-level experiment uses Erdos-Renyi graphs with scalar node feature one]]", "[[Training graphs of 20 to 30 nodes and test graphs of 50 to 100 nodes]]", "[[The graph-level experiment trains a one-layer GIN with generalized norm-based pooling]]", "[[The graph-level experiment trains with RMSprop and grid-searches hyperparameters]]", "[[Squared loss]]"]
unreported: [initialization]
shows: []
quantity: []
uses: ["[[Generalized norm-based pooling]]"]
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
supports: ["[[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]"]
review: draft
---

On the [[Harmonic task|harmonic task]], after training on [[The graph-level experiment uses Erdos-Renyi graphs with scalar node feature one|Erdős–Rényi graphs]] of 20 to 30 nodes and testing on graphs of 50 to 100 nodes, a [[The graph-level experiment trains a one-layer GIN with generalized norm-based pooling|one-layer GIN with generalized norm-based pooling]] achieves test mean absolute percentage error (MAPE) $2.5\pm0.9$ on Barabási–Albert graphs, $0.9\pm0.5$ on expanders, $1.9\pm1.3$ on 4-regular random graphs, $14.7\pm6.3$ on random trees and $2.4\pm2.4$ on ladder graphs. The best baseline among the compared methods has MAPE $78.4\pm40.8$, $11.9\pm18.6$, $1179.3\pm310.6$, $149.4\pm34.9$ and $1138.4\pm283.3$ on the same five families (Table 1). On the Erdős–Rényi test graphs of 50 to 100 nodes, the GIN with GNP is the only successful model on the harmonic and inverse-node-count tasks among the pooling functions compared, and none of the 16 combinations of the basic pooling functions succeeds on the harmonic task (Section 4.2 and Figure 1).

```quote
GIN with GNP showed near-perfect extrapolation performances on all three tasks, and especially for harmonic and invnode, GIN with GNP was the only successful model.
[...]
We also tested the extrapolation performance using large test graphs with distinctive structures.
As seen in Table 1, GIN with GNP showed near-perfect performance only except for harmony on random trees, and maxdegree on ladder graphs.
Especially, on invsize and harmony, it significantly outperformed the best baseline.
```

## Method

The source trains a one-layer GIN of hidden dimension $32$ with two fully connected layers as the MLP readout on Erdős–Rényi graphs with edge probabilities $0.1$ to $0.9$; every node carries the scalar feature $1$. Training uses $5{,}000$ graphs of 20 to 30 nodes and validation $1{,}000$ graphs of the same sizes; test uses $2{,}500$ Erdős–Rényi graphs of 50 to 100 nodes and $2{,}500$ graphs of each of five structured families (ladder, 4-regular, random tree, expander and Barabási–Albert) of 50 to 100 nodes. The GNP model is trained with RMSprop and the baselines with Adam or RMSprop, for 200 epochs, with learning rates and norm clipping chosen by validation loss; test error is measured by MAPE (Section 4.2, Appendix B.1 and Table 7).

## Remarks

- The experiment supports [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]] as finite-width evidence on the same task as the proved result [[A one-layer GNN with generalized norm-based pooling learns the harmonic task in the NTK regime]]: GNP encodes the inverse and sum structure of the harmonic target, and the trained GIN extrapolates to graphs three to four times larger where basic pooling fails.
- The result does not say that every task or architecture extrapolates with GNP: on the node-level tasks of the source, GNP is second best on shortest paths behind min aggregation and all methods are near perfect on bfs, and on the set-level tasks the source reports GNP performing best overall (Section 4.3, Section 4.4 and Tables 2–3).
- The source does not report the initialization of the network or of GNP, so initialization is listed under `unreported`.
