---
type: architecture
summary: "Theory specific to message passing on graphs."
aliases: [GNN]
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A graph neural network updates every node by aggregating a permutation-invariant function of its neighbors' features with the node's own features, layer by layer, so the architecture assumes the graph structure and nothing else about the data; the Weisfeiler-Lehman test bounds what any such network can distinguish ([[xu2018how]]; [[morris2019weisfeiler]]), the same pair of results holds at every order $k$ against the set-based $k$-WL ([[morris2019weisfeiler]]), and stacking many layers makes the node features indistinguishable ([[zhao2020pairnorm]]).

**Graph neural networks** are the networks that learn from graph-structured data: a graph, a feature vector at every node, and labels or regression targets to fit. The theory of this page is about what the architecture itself buys and costs, whatever the task: what a message-passing network can represent, what its structure assumes about the data, and the failure modes that come with stacking its layers. The criterion the field uses for representational power is the [[Weisfeiler-Leman test]] of graph isomorphism: a network is as powerful as the test when it separates exactly the pairs of graphs the test separates. [[xu2018how]] set this question for the class of aggregation-based GNNs and answered it in both directions — no such network separates graphs the test does not, and one with injective aggregation and enough layers separates every pair the test does — and [[morris2019weisfeiler]] proved the same equivalence node by node and lifted it to higher orders. The expressivity question, with the aggregators ranked by what they capture, is the subject of [[Expressivity of graph neural networks]]; this page states what the architecture is, what its structure assumes, and the theory that is specific to it.

## Definition

The architecture is one update rule and a readout. The update rule, from [[xu2018how]], is the condition every result on this page holds under:

![[Message-passing GNN]]

Two examples of the rule make it concrete. The graph convolutional network (GCN) of [[xu2018how]] takes the mean of the features of a node and its neighbors and passes the mean through one linear map and a rectified linear unit:

$$h_v^{(l)} = \varphi\Big(W^{(l)} \cdot \operatorname{MEAN}\{h_u^{(l-1)} : u \in N_G(v) \cup \{v\}\}\Big),$$

which is Eq. (2.3) of the source with the wiki's letters: $W^{(l)}$ the weights of layer $l$, $\varphi$ the activation, $l$ counted from one. The Graph Isomorphism Network (GIN) of the same source sums the node's own feature and its neighbors' features, with a weight on the node's own, and passes the sum through an MLP:

$$h_v^{(l)} = \operatorname{MLP}^{(l)}\Big((1+\varepsilon^{(l)}) \cdot h_v^{(l-1)} + \sum_{u \in N_G(v)} h_u^{(l-1)}\Big),$$

which is Eq. (4.1) of the source, with $\varepsilon^{(l)}$ the weight the source writes `ε` in layer $l$. The readout maps the multiset of final node features to the embedding of the whole graph, and is any permutation-invariant function of it — a sum, as in Eq. (2.4) of the source, or a more sophisticated pooling:

$$h_G = \operatorname{READOUT}\big(\{h_v^{(L)} : v \in G\}\big).$$

A network that follows this update rule is a **message-passing GNN**; GIN's update is the form that meets the conditions of the lower bound below, and the mean aggregator of GCN is the form the upper bound bites. The [[Weisfeiler-Leman test]] is the yardstick the two directions are measured against: it refines a color on every node from the multiset of the colors of its neighbors, and separates two graphs when their colors diverge.

## What its structure assumes

The architecture makes three commitments that the results below inherit.

- **The graph is the data.** Every layer reads only the graph structure and the features of a node and its neighbors; a node's feature after $l$ layers summarizes its $l$-hop neighborhood. A result about what a message-passing network represents therefore has to say what its aggregation over the neighbor multiset does, and nothing about the distribution of the graphs is assumed anywhere on this page.
- **The aggregation is permutation invariant.** The neighbors of a node form a [[Multiset]] of feature vectors — the same vector can occur twice, because different nodes can carry it — and the aggregation is a function of the multiset, not of any ordering of the neighbors. This is what makes the comparison with the [[Weisfeiler-Leman test]] direct: the test refines colors over the same multisets, so a network that aggregates injectively can at best match the test, never beat it.
- **Depth is where the information travels.** A network of $L$ layers mixes each node with its $L$-hop neighborhood, so the depth is the range of the propagation ([[xu2018how]]: after $k$ iterations of aggregation a node captures the structural information within its $k$-hop neighborhood). The two sources stand side by side on what depth costs: [[zhao2020pairnorm]] report that the decay of performance with the number of layers is partly attributed to [[Oversmoothing|oversmoothing]], which [[Oversmoothing in a GNN]] measures, and propose PairNorm to hold it back.

## Theory specific to it

**The Weisfeiler-Lehman bound.** The first result bounds every [[Message-passing GNN|message-passing]] network by the test: if a network maps two non-isomorphic graphs to different embeddings, the test separates them too.

![[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]]

The matching direction needs one concrete architecture: with [[Injective aggregation and readout|injective aggregation and readout]] and a sufficient number of layers, a network separates every pair the test separates.

![[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]]

GIN is the architecture that meets the conditions: its update is injective on the pair (node, neighborhood) for infinitely many values of the weight $\varepsilon^{(l)}$, including every irrational one, and its readout sums the node features and concatenates across layers, which is injective on the multisets GIN computes.

![[GIN update is injective on node-neighborhood pairs]]

![[GIN's readout generalizes the WL subtree kernel]]

The criterion is about distinguishability, not learning: the source says its results "do not directly speak about the generalization ability of GNNs", and the experiments below report fitting and test accuracy, not the theory's quantities. [[xu2018how]] rank the common aggregators by what they capture: the sum sees the full multiset, the mean only the distribution of its elements, and the max only which elements occur.

![[Sum aggregation represents injective functions over multisets]]

![[Mean aggregation identifies multisets with the same distribution]]

![[Max aggregation identifies multisets with the same underlying set]]

![[A 1-layer perceptron cannot separate every pair of multisets]]

The same equivalence, stated node by node for the one-dimensional tests and networks and lifted to every order $k$, is on [[Expressivity of graph neural networks]]; the two results that do so are [[The Weisfeiler-Lehman coloring refines any 1-GNN coloring]] and [[A 1-GNN matches the power of the 1-WL test for suitable weights]], with the matching pair for $k$-sets being [[A k-GNN is no more powerful than the set-based k-WL]] and [[A k-GNN matches the power of the set-based k-WL for suitable weights]].

**Higher-order message passing.** The $k$-GNN of [[morris2019weisfeiler]] passes messages between the $k$-element sets of nodes that share $k-1$ elements, rather than between nodes, and its hierarchical variants initialize the features of a $k$-GNN from the features learned by the $(k-1)$-GNNs below it. On the seven graph classification benchmarks, the hierarchical 1-2-3-GNN outperforms the $1$-GNN baseline on all seven and is on par with the graph kernels, a gain the source calls slight; on the twelve regression targets of QM9, all the hierarchical variants beat the $1$-GNN on eleven of the twelve.

![[Higher-order information helps in graph classification and regression]]

**The training data agrees with the ranking.** On the nine graph classification benchmarks of [[xu2018how]], GIN fits the training sets almost perfectly while the mean- and max-aggregating variants and the $1$-layer-perceptron variants severely underfit on many of them, and the training accuracies line up with the ranking the theory gives.

![[GIN fits its training sets almost perfectly while weaker variants underfit]]

**Depth: oversmoothing.** Stacking the layers of a message-passing network is what moves information between distant nodes, but it is also what makes the features collapse: as the layers stack, the node representations become indistinguishable, the phenomenon [[zhao2020pairnorm]] name [[Oversmoothing (definition)|oversmoothing]] and measure with the quantities row-diff and col-diff. The source isolates the effect by studying an SGC model, which has no parameters that grow with the number of convolutions, and finds that both measures fall monotonically with depth while the accuracy drops; its PairNorm normalization, applied between the layers of any GNN, keeps the total pairwise squared distance between node representations constant in the linear SGC convolution — for GCN and GAT the source says this is not guaranteed, because of the activation and dropout layers — and slows the decay of deeper GCN, GAT and SGC models.

![[Oversmoothing in a GNN]]

The property is defined at [[Oversmoothing (definition)]]; the planned [[Oversmoothing]] page will collect what is known about it. The source's own accounting is honest about what it proves: the constancy of the total pairwise squared distance under PairNorm is derived for the linear convolution, and for the nonlinear GNNs the experiments use the source measures the distances empirically.

## Open questions

- **What does a GNN represent when the WL test cannot say?** The bound of [[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]] is a ceiling shared with the test, and regular graphs are a known exception the test itself can miss, so they are outside what the test and every message-passing network can be said to separate. The planned [[Oversquashing]] page collects what is known about the companion failure, information from distant nodes compressed through bottlenecks in the graph; this page states neither.
- **What does the test's power cost?** Both sources measure power by distinguishing non-isomorphic graphs, and their experiments report fitting and test accuracy; what a separated pair costs in samples is not something either paper addresses. "A sufficient number of layers" in [[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]] is not made quantitative, and the matching theorems of [[morris2019weisfeiler]] are existential in their weights: they guarantee a suitable initialization exists without saying how it is found.
- **Why do the mean and max aggregators work where the theory says they fail?** The theory ranks the sum above the mean and the max, yet GNNs with mean aggregators such as GCN perform well on node classification, where the features are rich and the distribution of the neighborhood features carries the signal. [[xu2018how]] offer this as an explanation, not a result.
- **What holds oversmoothing at bay in general?** [[zhao2020pairnorm]] show one normalization that slows the decay on four benchmark datasets; whether the collapse is a property of the architecture that any normalization can hold back, or a property of the datasets and the training runs tried, is open. The residual connections the source compares with also slow the decay; adding skips on top of PairNorm brings no notable gains in the source's appendix, though its main text reports a slight further improvement.
- **What does higher-order message passing buy?** The experiments of [[Higher-order information helps in graph classification and regression]] show the hierarchical $k$-GNNs matching or beating the baselines on the datasets tried, and the source offers the hierarchy as an inductive bias rather than as extra power; whether the gains come from the higher-order structure or from the extra parameters is not settled, and the source reports that extending the $1$-GNN to match the parameter count did not improve any experiment.
