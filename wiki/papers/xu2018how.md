---
type: paper
title: "How Powerful are Graph Neural Networks?"
authors: [Keyulu Xu, Weihua Hu, Jure Leskovec, Stefanie Jegelka]
year: 2019
venue: International Conference on Learning Representations (ICLR 2019)
url: "https://openreview.net/forum?id=ryGs6iA5Km"
arxiv: "1810.00826"
summary: "Characterizes the expressive power of neighborhood-aggregation GNNs by the Weisfeiler-Lehman test, and builds GIN, whose sum aggregator meets that bound."
review: draft
---

## What it shows

- Characterizes the representational capacity of neighborhood-aggregation GNNs through the Weisfeiler-Lehman (WL) test: any aggregation-based GNN that maps two non-isomorphic graphs to different embeddings is also separated by the WL test ([[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]]).
- Shows that with injective neighborhood aggregation and an injective graph-level readout, and a sufficient number of layers, a GNN separates every pair of graphs the WL test separates ([[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]]).
- Shows that the sum aggregator can represent any injective function over multisets of node features ([[Sum aggregation represents injective functions over multisets]]), which yields the GIN architecture and its graph-level readout ([[GIN's readout generalizes the WL subtree kernel]]).
- Characterizes what the mean aggregator ([[Mean aggregation identifies multisets with the same distribution]]) and the max aggregator ([[Max aggregation identifies multisets with the same underlying set]]) do and do not capture, and shows that a 1-layer perceptron after aggregation cannot distinguish some finite multisets ([[A 1-layer perceptron cannot separate every pair of multisets]]).
- Reports experiments on 9 graph classification benchmarks in which GIN fits the training data almost perfectly while mean- and max-aggregating variants underfit, and the ranking of training accuracies follows the ranking of representational power ([[GIN fits its training sets almost perfectly while weaker variants underfit]]).

## Limits

The theory concerns discriminative power: whether two graphs get different embeddings, not what generalization follows from it. The theorems assume node input features from a countable universe ([[Countable input features]]); continuous features are left to future work. The framework covers neighborhood-aggregation (message-passing) GNNs; attention-weighted and LSTM aggregators are named as not covered.
