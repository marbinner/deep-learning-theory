---
type: concept
summary: "Bounds on the error of message-passing networks, by the size and the structure of the graphs."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Graph neural networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Generalization bounds for graph neural networks must account for graph structure and local permutation invariance, and are stated in terms of node-wise computation trees, stability under graph filters, or random graphs drawn from a graphon.

**Generalization of graph neural networks** is the study of how the error of a graph neural network on new graphs or new nodes is controlled by its error on the training graphs or nodes, together with properties of the graphs and the network. Unlike examples in standard statistical learning, the training objects here are graphs of varying sizes and degree structures, and a network shares its weights across all nodes and layers. The usual Rademacher or uniform-stability bounds for feedforward networks therefore do not directly apply; the results surveyed here adapt those tools to permutation-invariant, graph-structured computation, and make the dependence on graph degree, depth, graph size and filter spectrum explicit ([[garg2020generalization]]; [[verma2019stability]]; [[maskey2022generalization]]).

## Intuition

A message-passing network computes each node representation by unrolling a local neighborhood: after $L$ layers, the representation of a node depends only on its depth-$L$ computation tree, a rooted tree of features and edges. [[garg2020generalization]] exploit this locality: the graph-level prediction is an average of node-level predictions, so the complexity of the whole GNN on a sample of graphs is bounded by the complexity of classifying those trees. The price is a dependence on the branching factor of the sampled computation trees, and on the depth and hidden width.

A second route treats the training algorithm as a randomized procedure. If two training sets differ in one example, a stable algorithm changes its predictions little, and a small stability parameter forces a small expected generalization gap. [[verma2019stability]] bound this stability for a single-layer graph convolutional network: the graph filter enters through its largest absolute eigenvalue, which controls how much a single node's loss can affect the learned parameters after $T$ steps of stochastic gradient descent.

The third route changes the scaling assumption. Instead of thinking of each graph as one example independent of its size, [[maskey2022generalization]] treat graphs as samples from random graph models (graphons). Adding nodes to a graph then adds samples from the underlying metric-measure space, and a mean-aggregation message-passing network approaches a continuous message-passing network on the graphon. Their generalization bound therefore shrinks as the typical graph size grows, not only as the number of training graphs grows.

## The smallest model that shows it

The simplest model that exhibits a graph-dependent generalization bound is the single-layer graph convolutional network on a fixed graph, whose training examples are one-hop ego-graphs: each training point is one node with its immediate neighborhood, so the graph structure enters only through the entries of a graph filter. In this setting [[verma2019stability]] obtain a uniform-stability bound in which the graph filter enters only through its largest absolute eigenvalue.

![[A single-layer GCNN trained by SGD is uniformly stable with parameter bounded by its graph filter eigenvalue]]

The bound is instructive in both directions. A normalized filter whose largest eigenvalue stays bounded as the graph grows gives a stability parameter of order $1/n$, and hence a generalization gap that decays with the number of training examples. An unnormalized adjacency filter has eigenvalues growing with the graph size, so its bound worsens as the graph grows; the source uses this contrast to argue that the spectral design of the filter is part of a generalization guarantee ([[verma2019stability]]).

## Formal statement

Three families of results formalize the intuitions above ([[garg2020generalization]]; [[verma2019stability]]; [[maskey2022generalization]]). They share the goal of controlling the error on unseen graphs, but they condition on different properties of the data and architecture, and their bounds depend on different quantities.

The first step of [[garg2020generalization]] reduces the empirical Rademacher complexity of a locally permutation-invariant GNN on graphs to that of its node-wise computation trees.

![[The empirical Rademacher complexity of GNNs is bounded by that of their computation trees]]

Bounding the complexity of a single tree then gives the data-dependent bound in terms of branching factor, depth, embedding dimension, parameter bounds and sample size ([[garg2020generalization]]).

![[The empirical Rademacher complexity of a GNN is bounded by its branching factor, depth, width and sample size]]

For a single-layer GCNN trained by SGD, the stability bound of the previous section plugs into the standard uniform-stability generalization bound and yields an explicit bound on the expected generalization gap ([[verma2019stability]]).

![[The generalization gap of a single-layer GCNN is bounded by a power of its graph filter eigenvalue]]

Finally, for mean-aggregation message-passing networks on random graphs, the generalization error can be bounded by a term that decays with the number of training graphs plus a complexity term that depends on the distribution of graph sizes and on the metric-measure spaces of the graphon models ([[maskey2022generalization]]).

![[The expected squared generalization gap of a mean-aggregation MPNN decreases with graph size]]

## Evidence and limits

All five bounds above are proved theorems in their sources, not numerical observations. [[garg2020generalization]] prove the reduction to computation trees by a direct convexity argument, and prove the tree bound with a covering number and Dudley's entropy integral; their bound requires a locally permutation-invariant mean-field architecture, bounded-degree computation trees, bounded node features, Lipschitz and bounded update functions, a margin loss and binary graph classification. It applies to the paper's GNN class; the paper only outlines an approach for port-numbered GNNs and leaves a detailed generalization bound for them to future work, and it reports no experiments for the generalization bounds. The bound is data-dependent and can be much tighter than the VC-dimension bounds of Scarselli et al. (2018) for their restricted GNN setting, but it is stated for the fixed GNN class rather than for an arbitrary training algorithm.

The stability bound of [[verma2019stability]] is for a single layer and for one-hop ego-graphs; extending it to multilayer graph convolutional networks is left as future work. The bound grows with powers of that eigenvalue and with the number of SGD iterations $T$, so it is only useful when the filter spectrum and iteration count are controlled; the source's own experiments on citation networks find the bound pessimistic in its dependence on the number of steps. The expected generalization gap is over the randomness of SGD, with the parameter initialization held fixed.

The graphon bound of [[maskey2022generalization]] assumes that the graphs of each class are sampled from class-conditional random graph models on metric-measure spaces of finite Minkowski dimension, with Lipschitz kernels and signals, uniformly positive kernel degree, and a mean-aggregation architecture with Lipschitz message and update functions. The bound has a complexity term with exponential dependence on depth and polynomial dependence on the Lipschitz bound of the message and update functions, and a separate explicit factor $2^\Gamma$ that is exponential in the number of classes (the source notes that regularization can mitigate the depth dependence and that representative class counts can eliminate the class dependence); it applies to graph classification rather than node classification. The source's experiments on synthetic random graphs report bounds smaller than comparable Rademacher and PAC-Bayes bounds, while the authors also note that the theoretical decay with graph size can be slower than what is observed. There is no figure in the wiki that illustrates GNN generalization, so this page has no figure.

## Relation to other ideas

The tools are shared with the rest of learning theory. The Rademacher complexity used by [[garg2020generalization]] is the [[Rademacher complexity (definition)]], and the stability argument of [[verma2019stability]] uses the [[Uniform stability]] condition and its relation to the [[Generalization gap (definition)]]. The graphon viewpoint connects the analysis to the [[Random graph model]] and to the theory of dense graph limits, and shows how a growing graph can supply many correlated samples from one underlying distribution ([[maskey2022generalization]]).
