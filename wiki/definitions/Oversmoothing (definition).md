---
type: definition
kind: property
summary: "A property of a deep graph neural network: as message-passing layers are stacked, the feature vectors of different nodes become so similar that they can no longer be told apart."
source: "[[zhao2020pairnorm]]"
locator: "Section 2.1"
review: draft
---

**Oversmoothing** is the failure of a deep [[Graph neural networks|GNN]] whose layers each apply a smoothing operation over the graph: as the number of layers grows, the feature vectors of different nodes become more and more similar, until the representations of nodes that should be distinguished — nodes of different classes, or of different parts of the graph — are nearly alike. [[zhao2020pairnorm]] separate two readings of the same phenomenon. **Node-wise oversmoothing** is when the features of different nodes become too similar to each other. **Feature-wise oversmoothing** is when the features of every node converge, under repeated *symmetrically normalized* Laplacian smoothing, to the same degree-dependent stationary point, which depends only on the graph structure and not on the input features, so that the input signal is washed away. The source states that the term "lacks a formal definition" and proposes the two measures row-diff and col-diff to quantify the two readings: row-diff is the average pairwise $\ell_2$ distance between the feature vectors of the nodes, and col-diff the average pairwise $\ell_2$ distance between the columns of the representation matrix after each column is divided by its own $\ell_1$ norm.

> [!notation]
> - $\mathrm{rd}$ — one of the two measures of [[zhao2020pairnorm]], the average $\ell_2$ distance between all pairs of node feature vectors, the rows of the representation matrix. The source writes the measure as `row-diff`; this wiki abbreviates it as `$\mathrm{rd}$` and the other as `$\mathrm{cd}$`.
> - $\mathrm{cd}$ — the other measure of [[zhao2020pairnorm]], the average $\ell_2$ distance between all pairs of columns of the representation matrix, after each column is divided by its $\ell_1$ norm. The source writes the measure as `col-diff`.

```quote
Among these, perhaps the least understood one is oversmoothing, which indeed lacks a formal definition. [...] However when GCN goes deep, the performance can suffer from oversmoothing where node representations from different clusters become mixed up. Let us refer to this issue of node representations becoming too similar as node-wise oversmoothing. [...] Another way of thinking about oversmoothing is as follows. Repeatedly applying Laplacian smoothing too many times would drive node features to a stationary point, washing away all the information from these features. [...] We will refer to this viewpoint as feature-wise oversmoothing.
```

## Remarks

The term oversmoothing was coined in the work the source credits with first calling attention to it — Li et al. (2018), who showed that the graph convolution of GCN is a form of Laplacian smoothing whose repeated application makes the features of the nodes of a connected graph converge to similar values; [[zhao2020pairnorm]] gives the term its two readings and its two measures, but states that it "indeed lacks a formal definition", and the phenomenon had been observed before that work. Oversmoothing is one of three factors the source names for the drop in accuracy of deep GNNs, alongside overfitting from the growing number of parameters and vanishing gradients; the source isolates it by studying an SGC model, which has no parameters that grow with the number of convolutions and so leaves oversmoothing as the only candidate cause. The property is the subject of the planned [[Oversmoothing]] page; this page states what the term means so that the results on [[Graph neural networks]] can name it.
