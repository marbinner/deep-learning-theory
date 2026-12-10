---
type: paper
title: "Deeper Insights into Graph Convolutional Networks for Semi-Supervised Learning"
authors: [Qimai Li, Zhichao Han, Xiao-Ming Wu]
year: 2018
venue: "AAAI Conference on Artificial Intelligence (AAAI 2018)"
arxiv: "1801.07606"
summary: "Shows that the graph convolution of a GCN is a form of Laplacian smoothing, and that repeated smoothing makes the features of a connected component equal in the row-normalized case and degree-scaled in the symmetric one."
review: draft
---

## What it shows

- Observes that the graph convolution of a GCN is symmetric Laplacian smoothing with the weight `γ = 1` on the neighbours' features, so the operation that makes a shallow GCN work is the operation that a deep one repeats ([[Symmetric Laplacian smoothing]]).
- Proves that if a graph has no bipartite component, then for every signal and every smoothing weight between zero and one the repeated smoothing converges to a combination of the indicator vectors of the connected components; in the row-normalized form the features of the nodes of one component become equal, and in the symmetric form they become proportional to the inverse square root of the node's degree ([[Repeated Laplacian smoothing converges within each connected component]]).
- Reports, as an illustration rather than as a theorem, the embeddings of the nodes of Zachary's karate club under GCNs of one to five untrained layers: two classes are separated at two layers and mixed at three, four and five ([[Oversmoothing (definition)]]).
- Proposes co-training with a random walk model and self-training to train a GCN from very few labels, and reports that both improve over GCNs on Cora, CiteSeer and PubMed across the labeling rates it tests, 0.5% to 5% on the first two and 0.03% to 0.3% on PubMed (the source's Tables 3 to 5).

## Limits

The theorem is about the linear smoothing operator, not about a trained GCN: it has no weights, no activation and no training, and its conclusion is that the features of a connected component carry only the component and, in the symmetric case, the node's degree, not that the accuracy of a classifier falls. The source reports, without a table, that the classification accuracy decreases drastically as the number of layers grows, which it says is probably due to overfitting, and illustrates the mixing of the embeddings on the one small karate-club dataset. The source notes that adding a self-loop removes bipartite components, so the hypothesis of the theorem is met by the graph convolution it analyses. It states the convergence as the number of applications grows without giving a rate.