---
type: concept
summary: "Message passing distinguishes graphs no better than the Weisfeiler-Leman test."
home:
  - "[[Architectures]]"
  - "[[Expressivity]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> A graph neural network that updates nodes by message passing distinguishes pairs of graphs no better than the Weisfeiler-Leman test, and with injective aggregation and readout and a sufficient number of layers it does as well: the two then separate exactly the same pairs ([[xu2018how]]; [[morris2019weisfeiler]]).

**Expressivity of graph neural networks** is what a message-passing [[Graph neural networks|graph neural network]] can distinguish: which pairs of input graphs it maps to different embeddings, and how that compares with the [[Weisfeiler-Leman test]] of graph isomorphism. [[xu2018how]] set the question for the class of aggregation-based GNNs and answered it in two directions — no such GNN separates graphs the test does not, and one with injective aggregation and enough layers separates every pair the test does; [[morris2019weisfeiler]] proved the same equivalence for the one-dimensional tests and networks node by node, and lifted it to higher orders. The criterion matters because it bounds what any message-passing architecture — whatever its weights, depth or training — can represent: pairs of graphs the test cannot separate, such as regular graphs, are out of reach for every network in the class.

## Intuition

A message-passing GNN computes, layer by layer, a function of each node's neighborhood: a node's feature after a few layers summarizes the subtree of that depth around it. The [[Weisfeiler-Leman test]] does the same thing with colors instead of vectors: it refines a color on every node from the multiset of the colors of its neighbors, and separates two graphs when their colors diverge. The GNN's aggregation is a soft, learnable version of the same refinement, so the two are compared in power directly: whatever pair of graphs the GNN separates, the test can separate too, because the test's colors are at least as fine as the GNN's features ([[The Weisfeiler-Lehman coloring refines any 1-GNN coloring]]); and whatever pair the test separates, a GNN with [[Injective aggregation and readout|injective aggregation and readout]] and enough layers separates as well, because an injective map of the multisets preserves every distinction the test's hash makes ([[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]]).

The criterion is about distinguishability, not learning. A network can separate graphs the test separates without any training run finding that separation, and the source of the upper bound is explicit that its results "do not directly speak about the generalization ability of GNNs" ([[xu2018how]]). The empirical section of this page reports where the theory and the practice agree on the source's benchmarks.

## The smallest model that shows it

The smallest setting that shows the bound is a [[Message-passing GNN|message-passing GNN]] of any depth with any aggregation and any weights, compared with the test run on the same graphs: the test's colors refine the network's features at every node, so a pair the network separates is a pair the test separates.

![[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]]

![[The Weisfeiler-Lehman coloring refines any 1-GNN coloring]]

The matching direction needs one concrete architecture to show that the bound is attained: the GIN layer, whose update sums the node's own feature and its neighbors' features with a weight on the node's own and passes the sum through an MLP, is injective on the pair (node, neighborhood) for all but countably many values of that weight, so GIN with a sum readout reaches the test's power ([[GIN update is injective on node-neighborhood pairs]], [[GIN's readout generalizes the WL subtree kernel]]).

## Formal statement

The two directions, from [[xu2018how]], for the class of aggregation-based GNNs with input features from a countable set:

![[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]]

![[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]]

The same equivalence, stated node by node for the one-dimensional tests and networks, from [[morris2019weisfeiler]], with the matching direction for every order:

![[The Weisfeiler-Lehman coloring refines any 1-GNN coloring]]

![[A 1-GNN matches the power of the 1-WL test for suitable weights]]

![[A k-GNN is no more powerful than the set-based k-WL]]

![[A k-GNN matches the power of the set-based k-WL for suitable weights]]

The architecture-level facts the two directions rest on, from [[xu2018how]]:

![[Sum aggregation represents injective functions over multisets]]

![[Mean aggregation identifies multisets with the same distribution]]

![[Max aggregation identifies multisets with the same underlying set]]

![[A 1-layer perceptron cannot separate every pair of multisets]]

## Evidence and limits

Both sources report experiments consistent with the theory. On the nine graph classification benchmarks of [[xu2018how]], GIN fits every training set almost perfectly while the mean- and max-pooling variants and the 1-layer-perceptron variants severely underfit, and no GNN's training accuracy exceeds that of the WL subtree kernel — the ranking the representational-power theory predicts:

![[GIN fits its training sets almost perfectly while weaker variants underfit]]

On the seven classification benchmarks and the QM9 regression targets of [[morris2019weisfeiler]], the hierarchical higher-order variants match or beat the 1-GNN baseline and the graph kernels:

![[Higher-order information helps in graph classification and regression]]

The limits of the theory are the source's own. The upper bound covers exactly the [[Message-passing GNN|message-passing]] class; architectures outside it — attention-weighted averaging and LSTM pooling in [[xu2018how]]'s own accounting — are not bounded by it. The lower bound assumes countable input features; for continuous features [[xu2018how]] writes that "uncountable sets [...] need some further considerations" and leaves them open. "A sufficient number of layers" is not quantified. The matching theorems of [[morris2019weisfeiler]] are existential in their weights: a suitable architecture and initialization exists, and training is not shown to find it. Both sources measure power by distinguishing non-isomorphic graphs; neither says what a separated pair costs in sample complexity, and the experiments report fitting and test accuracy, not the theory's quantities.

## Relation to other ideas

The criterion is a ceiling shared with the [[Weisfeiler-Leman test]] itself: regular graphs are the standard pair no message-passing GNN separates, because the test colors them alike. The $k$-GNNs of [[morris2019weisfeiler]] lift the ceiling to the set-based $k$-WL and match it with suitable weights ([[A k-GNN is no more powerful than the set-based k-WL]], [[A k-GNN matches the power of the set-based k-WL for suitable weights]]); their hierarchical variants keep that capacity while learning the features end to end, and the source offers the hierarchy as an inductive bias, not as extra power. Within the wiki, the question sits with [[Expressivity of transformers]], which asks the parallel question for sequence models, and with [[Universality of invariant and equivariant networks]], which asks what a symmetry-constrained architecture can represent; the permutation invariance of the aggregation is the same constraint seen from the symmetry side. GIN's use of the universal approximation theorem — an MLP stands for the injective multiset function of Corollary 6 — links it to [[Universal approximation theorem]].