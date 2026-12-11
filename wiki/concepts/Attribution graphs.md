---
type: concept
summary: A directed graph of the direct linear effects between the active features, token embeddings, reconstruction errors and output logits of a sparse replacement model on one prompt.
home: "[[Interpretability]]"
prerequisites: ["[[Transcoders and crosscoders]]", "[[Circuits and mechanistic interpretability]]", "[[Transformer circuits framework]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> An attribution graph is a directed graph of the direct linear effects between the active features, token embeddings, reconstruction errors and output logits of a sparse replacement model on one prompt, and it is how a circuit is read off a single prompt feature by feature.

**Attribution graphs** are the object that [[Circuits and mechanistic interpretability|circuit analysis]] of a single prompt reads. Their nodes are the features that the model's computation uses at that prompt, together with the token embeddings, the output logits and the part of each MLP output that the sparse dictionary does not reconstruct; their edges say how much the activation of one node contributes to the preactivation of another. The graph is built in a [[Local replacement model]], in which a [[Cross-layer transcoder]] stands in for the MLPs and the attention patterns and normalization denominators of the prompt are frozen, so that the direct effects between features are linear and the graph is a linear decomposition of each feature's activity. The method is the one of [[Ameisen et al. 2025]], who describe its construction as essentially that of the per-prompt attribution graphs of [[dunefsky2024transcoders]], extended to cross-layer transcoders.

## Intuition

The obstacle is the MLP. A feature of an earlier layer reaches a later one through the MLP's nonlinearity, so the strength of the connection is the derivative of the later feature's preactivation with respect to the earlier feature's activation, and that derivative changes from one input to the next. [[dunefsky2024transcoders]] put the point sharply for sparse autoencoders: both the earlier feature's activation and the derivative are input-dependent, so a circuit of autoencoder features through an MLP has no edge weight that is a property of the model. A transcoder avoids this because its features bridge the sublayer: its output is a sparse linear combination of decoder vectors, and a later feature's encoder reads that sum directly.

The factorization is the one of [[Transcoder feature attributions factor into an activation and a weight]]. The contribution of an earlier transcoder feature to a later one is its activation times the inner product of its decoder vector with the later feature's encoder vector, and the second factor is fixed once the two dictionaries are trained ([[dunefsky2024transcoders]], Section 3.2.1). [[Ameisen et al. 2025]] extend the same factorization to a whole model of cross-layer transcoders and to features at different token positions: the contribution is the earlier feature's activation times a virtual weight, which is the sum over all linear paths from the source feature's decoder vectors to the target feature's encoder vector, through the residual stream and the output-value circuits of attention. Because the attention patterns and the normalization denominators are frozen, each of those paths is linear in the source activation.

The graph collects these contributions on one prompt. An edge from a feature node to a later node has the weight of the source feature's activation times the virtual weight; an edge from an embedding or error node is the product of that node's output vector, the stop-gradient Jacobian and the target's input vector, with no source activation. Because every nonlinearity has a stop-gradient, the preactivation of a feature is the sum of the weights of the edges into it ([[Ameisen et al. 2025]], Section "Attribution Graphs"). The graph is therefore a linear decomposition of each feature's activity on that prompt; in the influence metric that the source defines, the strength of a path from an embedding to a logit is the product of its edge weights, after each weight is replaced by its absolute value and the incoming edges of each node are normalized to sum to one. It is local in two ways: the attention patterns and the normalization denominators are those of the prompt, and the reconstruction error of the dictionary is carried by error nodes that have no input edges. A different prompt gives a different graph.

## The smallest model that shows it

The source's first worked example is a prompt that asks for an acronym. The model is given the text "The National Digital Analytics Group (N" and completes it with "DAG", and the graph of the target token has three paths, one from each of the words that supply a letter of the acronym ([[Ameisen et al. 2025]], Section "Attribution Graphs"). Each path runs through features for saying the first letter of a word in the right position, and from them to a feature for saying "DAG" and to the logit. The source also finds features for "in an acronym" and for "in an N at the start of an acronym", which promote the logit, and it reports that the word "National" has little influence on it; the authors suggest that its contribution is mostly through attention patterns, which the graph does not explain.

The smallest formal object is a single feature node. Its preactivation is the sum of the weights of the edges that enter it, and the proposition below states that this holds for every feature node of every graph. A graph of one feature and one target token is that identity with three nodes and two edges: the embedding writes to the feature and the feature writes to the logit, and the feature's preactivation is the sum of its input edges.

## Formal statement

Three definitions fix the objects. The first is the graph itself, with its four kinds of node and its edge weight.

![[Attribution graph]]

The graph is built in the local replacement model of one prompt, which is the model that the graph describes.

![[Local replacement model]]

The quantity that the graph is read with, and that the pruning and the validation below use, is the influence of a node on the output logits.

![[Influence of a node in an attribution graph]]

The linear decomposition is the property that makes the graph a circuit description rather than a picture.

![[The preactivation of a feature in an attribution graph is the sum of its incoming edges]]

The first empirical statement is the validation of the graph by intervention: the influence that the graph assigns to a pair of features is compared with the effect of ablating the source feature in the underlying model.

![[The influence of one feature on another in an attribution graph tracks the effect of ablating it]]

A graph of a short prompt has too many nodes and edges to read, so it is pruned before it is shown. The pruning keeps the nodes and edges that carry most of the influence on the logits.

![[Pruning an attribution graph removes an order of magnitude of its nodes at a fifth of its completeness]]

The last statement compares the graphs of two dictionaries on the same prompts: the choice of dictionary changes how much of the path from the embeddings to the logits the graph accounts for.

![[A graph built from cross-layer transcoders traces more of the path from embeddings to logits than one built from per-layer transcoders]]

## Evidence and limits

The graph describes a local replacement model that may use different mechanisms from the underlying model; the source measures the difference by comparing their responses to perturbations. The source's measure of the replacement model is the fraction of prompts on which its most likely next token is the model's.

![[A cross-layer transcoder reproduces the model's next token on half of the prompts tested]]

The local replacement model that the graph describes matches the underlying model exactly on the prompt by construction.

The source also reports the average path length from the embedding nodes to the logit nodes, a measure of graph complexity, which the cross-layer dictionary shortens by collapsing a repeated feature into one node.

![[A cross-layer transcoder collapses a chain of repeated features into one and shortens the attribution path]]

The limits are the ones the source lists, and each bears on what a graph can show.

- **The attention patterns are frozen.** The graph contains the effect of attention through its output-value circuits, and it does not say how the query-key circuits produced the pattern. The source reports that this can make the graph miss the interesting part of a computation: on an induction prompt, the graph says that the model predicts "Sally" because "Sally" appears earlier, and does not show the induction head that attends to it ([[Ameisen et al. 2025]], Section "Missing Attention Circuits").
- **The reconstruction error is hidden in the error nodes.** A dictionary that does not reconstruct an MLP output leaves part of the computation unexplained, and an error node has no input edges. The source reports that on some prompts, such as an obfuscated request, almost all the nodes on the prompt tokens are error nodes ([[Ameisen et al. 2025]], Section "Reconstruction Errors & Dark Matter").
- **Only active features are shown.** The graph displays the features that are active on the prompt, and the source says that a feature which is absent because another suppressed it can be part of the mechanism. It reports a circuit in which "can't answer" features are suppressed by features for known entities, and says that the graph does not show this by default ([[Ameisen et al. 2025]], Section "The Role of Inactive Features & Inhibitory Circuits").
- **The graph is complex even after pruning.** The source reports that a pruned graph of a short prompt typically has hundreds of features and thousands of edges, that a concept is often spread over several features, and that features can influence one another by several paths of different signs ([[Ameisen et al. 2025]], Section "Graph Complexity").
- **Features can sit at the wrong level of abstraction.** The source reports that a larger dictionary splits a feature into more specific ones, so that a general "say during" feature does not exist among the features it finds, and it groups features into supernodes by hand to compensate ([[Ameisen et al. 2025]], Section "Features at the Wrong Level of Abstraction").
- **The replacement model may use a different mechanism.** The source says that a dictionary can reconstruct the activations while computing the function another way, and that its perturbation experiments are coarse: they perturb groups of features and sweep the layer of the intervention ([[Ameisen et al. 2025]], Section "Mechanistic Faithfulness").

No figure of this wiki plots an attribution graph, so this page shows none.

## Relation to other ideas

**Activation patching.** [[Activation patching]] measures the effect of replacing one activation on one input, and an attribution graph computes a derivative instead. The graph's edges are not interventions: they are the linear effects in the replacement model, and the source validates them by intervening in the underlying model afterwards ([[Ameisen et al. 2025]], Section "Validating Attribution Graph Hypotheses with Interventions"). The influence statement above is the source's comparison of graph influence with an intervention effect, and it is a rank correlation rather than a claim that every edge would be reproduced by an intervention.

**Automated circuit discovery.** [[Automated circuit discovery]] scores the components or the edges of the model's computational graph and prunes it, as ACDC does with attention heads and MLPs ([[conmy2023towards]]) and as edge attribution patching does with a gradient approximation ([[syed2023attribution]]). An attribution graph is a different object in two ways: its nodes are features rather than components, and it is a graph of one prompt rather than a subgraph that is meant to hold for a task. The source places its method among these and says that the graph is locally valid rather than global ([[Ameisen et al. 2025]], Section "Circuit Discovery Methods").

**Attribution methods.** [[Attribution methods]] split a model's output into a share for each input feature, and the axioms and experiments on that page are about whether such a map is faithful to the model. The attribution in an attribution graph is not a share of the output: it is a term in the linear decomposition of a feature's preactivation in a replacement model, and its faithfulness is a separate empirical question.

**Transcoders and crosscoders.** The dictionary that makes the graph possible is the subject of [[Transcoders and crosscoders]]: a transcoder replaces an MLP sublayer with a sparse linear map, and a cross-layer transcoder reads at one layer and writes to the MLP outputs of that layer and every later one. The graph inherits the limits of the dictionary, and the comparison of the last formal statement is between two such dictionaries.

**The transformer circuits framework.** The virtual weight is a sum over the linear paths through the residual stream and the output-value circuits of attention, which is the decomposition of [[Transformer circuits framework]]. The query-key circuits are the part the graph leaves out, and the source says that extending the method to them is one of the most important directions for future work ([[Ameisen et al. 2025]], Section "Missing Attention Circuits").

**Causal abstraction and interpretability illusions.** A graph is a hypothesis about the mechanism of one prompt, and the source tests it by perturbation rather than treating it as an account of the model. Whether a graph that survives a perturbation experiment is a faithful description of the computation, or an artefact of the dictionary and the intervention, is the subject of [[Causal abstraction]] and [[Interpretability illusions]].
