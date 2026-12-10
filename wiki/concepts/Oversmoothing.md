---
type: concept
summary: "Node representations become indistinguishable as message-passing layers are stacked."
home: "[[Architectures]]"
prerequisites: ["[[Graph neural networks]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Stacking message-passing layers makes the features of different nodes converge to a common value, or to values that differ only through the node's degree. In the linear model this is exact, in a GCN it is proved under a condition on the weights, and in the models where it was measured the network no longer distinguishes the nodes it is meant to tell apart beyond a few layers.

**Oversmoothing** is the failure of a deep graph neural network whose layers smooth the features over the graph: as the layers are stacked, the feature vectors of different nodes become more and more alike, until the differences that carry the labels are gone. It is one of the three factors to which the drop in performance of deep GNNs is attributed, alongside overfitting from the growing number of parameters and vanishing gradients ([[zhao2020pairnorm]]). The subject sits between the architecture and its training: the smoothing is part of what a message-passing layer does, and what the layer does to the features can be computed exactly in the linear model, bounded for a GCN, and measured on trained models. This page states what the term means, works through the smallest model in which the collapse is exact, states the theorem for a GCN, and reports what the measurements find and where the accounts stop.

## Intuition

A message-passing layer replaces the feature vector of every node by a function of its own features and those of its neighbours. When that function is an average, a few layers spread the features of a labelled node across its cluster, which is why a shallow GCN works on a graph whose nearby nodes tend to share a label ([[li2018deeper]]; [[zhao2020pairnorm]]); repeating it mixes the features of nodes from different clusters, which is the failure the term names ([[li2018deeper]]; [[zhao2020pairnorm]]). After enough layers every node of a connected component carries the same feature vector, or one that differs only through the node's degree, and the input features are no longer recoverable from the output.

The term covers two readings of the same collapse. **Node-wise** oversmoothing is the features of different nodes becoming too similar to each other; **feature-wise** oversmoothing is every node's features converging to the same stationary point of the smoothing, which depends only on the graph and not on the input. [[zhao2020pairnorm]] names both and gives a measure for each, and states that the term "indeed lacks a formal definition".

![[Oversmoothing (definition)]]

## The smallest model that shows it

The smallest setting is a graph with no learned weights at all: each layer applies [[Symmetric Laplacian smoothing]], the degree-normalized average of a node's features with those of its neighbours, to the feature matrix. The operation is linear, so applying it many times is multiplying by a fixed matrix many times, and the limit of that product can be written down ([[li2018deeper]]).

![[Symmetric Laplacian smoothing]]

Take the smallest graph that is connected, two nodes joined by an edge. With a self-loop at each node the degree of each is two, and one smoothing step with $\gamma = 1$ replaces the two feature vectors by their average: if the nodes carry $1$ and $0$, both carry $1/2$ after one step, and nothing changes after that. The input cannot be recovered from the output, and no later layer can bring it back. A graph with more structure behaves in the same way in the limit, and the limit is known exactly ([[li2018deeper]]).

![[Repeated Laplacian smoothing converges within each connected component]]

On a connected graph the limit is one vector, the same at every node up to the degree factor of the symmetric form, and it is a combination of the component indicator alone: the features of the nodes of a component carry only which component they belong to. The theorem is about the linear smoothing operator, not about a trained network, and it is what makes "the features become indistinguishable" a statement about a matrix power rather than a metaphor. The source reads it as the mechanism that a deep GCN inherits, and reports the accompanying drop in accuracy separately, as an experiment ([[li2018deeper]]).

## Formal statement

A trained GCN replaces the fixed smoothing by a learned map and a rectified linear unit at every layer, so the linear limit no longer applies as it stands. Two formalizations of the collapse are in use. The first makes the phenomenon a property of a measure of the layer features, so that any architecture and any measure that satisfies the axioms can be compared; the second proves a rate for the forward pass of a GCN ([[rusch2023survey]]; [[oono2020graph]]).

![[Oversmoothing as exponential convergence of a node-similarity measure]]

The definition needs a measure, and the survey's canonical one is the square root of the Dirichlet energy of the features, the average squared distance across the edges of the graph ([[rusch2023survey]]).

![[Dirichlet energy of the node features]]

For a GCN the collapse is a theorem about the distance of the output from a subspace, not a statement about the Dirichlet energy. The distance is zero for the degree-weighted component indicators, which need not be the same across nodes of different degree, so it is a different formalization from the measure-based one, and the bound is a contraction by a factor per layer that multiplies the largest singular value of the layer's weights and a number from the spectrum of the graph ([[rusch2023survey]]; [[oono2020graph]]).

![[GCN output approaches a subspace of degrees and components exponentially]]

When the product of the weight scale and the spectral number is below one, the distance to the subspace falls exponentially, so the output keeps only the connected components and the node degrees for telling nodes apart. The bound holds at every layer, and the condition on the weights is the one that a trained GCN may or may not meet; the source proposes a weight scaling that keeps the maximum singular value above the threshold that the spectrum sets, and leaves the question of a trade-off with model complexity as a conjecture ([[oono2020graph]]).

## Evidence and limits

The measurements agree with the picture on the models that were tried, and they stop short of the theorem's setting in ways that matter ([[zhao2020pairnorm]]; [[rusch2023survey]]).

![[Oversmoothing in a GNN]]

The first measurement is on semi-supervised node classification, the task the theory is about. [[zhao2020pairnorm]] study an SGC model, which removes the learned projections and the activations and so leaves the smoothing as the only candidate cause of a drop with depth, and report that both of its measures fall monotonically with the number of convolutions on Cora and that the accuracy drops. Their PairNorm normalization, applied between the layers, slows the decay of deeper GCN, GAT and SGC models; the source derives the constancy of the total pairwise squared distance for the linear convolution and measures it for the nonlinear models.

![[The Dirichlet energy of deep GNN features falls exponentially]]

The second measurement is on the propagation alone. [[rusch2023survey]] replace the features of Cora by standard normal draws, propagate the features through GCN, GAT and GraphSAGE, and report that the Dirichlet energy and the mean average distance fall exponentially on the Texas, Cora and Cornell5 graphs; the grid result is one it cites from earlier work, not one it measures. The two measurements differ in what they hold fixed: the first trains a classifier and looks at its accuracy and its final-layer features; the second watches features pass through the propagation of the architectures, with Cora's input features replaced by standard normal draws, the features of Texas and Cornell5 not reported, and the training setup not reported.

The limits are of three kinds.

- **The theorems are about the forward pass.** [[GCN output approaches a subspace of degrees and components exponentially]] bounds the distance to a subspace; neither it nor [[Repeated Laplacian smoothing converges within each connected component]] says that the accuracy of a classifier falls. That link is an interpretation the sources state and support with experiments.
- **The theorem's condition is narrow on real graphs.** The contraction needs the weight scale times the spectral number below one, and [[oono2020graph]] reports that on the sparse citation networks it uses the threshold is about $1 + 3.6 \times 10^{-3}$, so only a narrow range of weights is covered; its experiments add edges to the graphs to widen the range. The theorem also assumes the rectified linear unit and has no readout, so it does not cover graph classification or other activations.
- **The measurements are on the models and graphs that were tried.** [[Oversmoothing in a GNN]] is an observation on four benchmark graphs at the depths it reports, and [[rusch2023survey]] measures the propagation on three graphs, with the features of Cora replaced by random draws, over at most 128 layers. Neither is a proof that a given architecture over-smooths.

The mitigations are reported as measurements too. PairNorm slows the decay on the four benchmark graphs of [[zhao2020pairnorm]]; the survey reports that DropEdge and a residual GCN still over-smooth on its three graphs, while GraphCON, G2, PairNorm and GCNII keep the Dirichlet energy approximately constant. The two reports on residual connections are not the same experiment: the first compares residual baselines on GCN and GAT, and the second propagates through a residual GCN with its own setup. The survey's own conclusion is the sharpest limit on what a mitigation buys: a deep GCN with a bias term keeps its Dirichlet energy approximately constant while its test accuracy still falls with depth, so keeping a measure constant is necessary but not sufficient for a deep GNN that performs well.

Two questions stay open. The first is whether the collapse causes the loss of accuracy or only accompanies it: the theorems bound the features without tying them to accuracy, and [[zhao2020pairnorm]] separates overfitting and vanishing gradients from oversmoothing in the SGC model and argues that oversmoothing is the remaining possible cause. That is an argument about one model rather than a general identification. The second is what holds the collapse back in a general architecture: [[zhao2020pairnorm]] shows one normalization that slows the decay on four graphs, and [[rusch2023survey]] reports several methods that keep one measure constant, one of which does not keep the accuracy. Whether the collapse is a property of the message-passing architecture that any normalization can address, or a property of the graphs and the training runs that were tried, is not settled by either source.

## Relation to other ideas

**Depth and expressivity.** The [[Weisfeiler-Leman test]] is the criterion against which the theory on [[Graph neural networks]] measures what a message-passing network can distinguish: the question there is which pairs of graphs or nodes the architecture can separate, and [[xu2018how]] state that their theoretical results "do not directly speak about the generalization ability of GNNs". Oversmoothing is a different question about depth: the architecture may have the power to separate nodes, and the features lose the information as the layers stack.

**Oversquashing.** The companion failure of deep GNNs is [[Oversquashing]]: information from distant nodes is compressed through bottlenecks in the graph, so that a deep network cannot pass it along even if its features do not collapse. [[rusch2023survey]] lists both, with graph bottlenecks and exploding or vanishing gradients, among the issues that keep GNNs shallow. The two failures are distinct: one is the features becoming alike, the other the information from distant nodes being compressed. The first is measured by the similarity of node features; the second is the subject of its own page.

**The cluster assumption and heterophily.** The smoothing is useful as long as nearby nodes share a label: [[zhao2020pairnorm]] says the averaging helps under the cluster assumption that nearby nodes tend to share a label, and [[rusch2023survey]] notes that oversmoothing can also hurt the ability of a GNN to handle heterophilic graphs, where a node's label tends to differ from its neighbours'. The same operation that spreads a label across a cluster mixes the features of nodes whose labels differ, which is the mechanism [[zhao2020pairnorm]] describes; [[rusch2023survey]] reports the effect on heterophilic graphs without giving the mechanism.

**Normalization, residuals and the depth of a GNN.** The methods that hold the collapse back change what a layer does: PairNorm rescales the features between layers ([[zhao2020pairnorm]]), and residual connections, GCNII and GraphCON change the propagation itself ([[rusch2023survey]]). What none of them settles is whether a GNN can be made deep without giving up the information that the layers carry; the survey's experiment with a bias term is the case that shows the two goals can come apart.
