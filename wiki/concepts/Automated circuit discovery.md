---
type: concept
summary: Finding the subgraph of a trained network that is responsible for a behaviour by scoring and pruning its components, rather than by hand.
home: "[[Interpretability]]"
aliases: [Circuit discovery, Automatic circuit discovery]
prerequisites: ["[[Circuits and mechanistic interpretability]]", "[[Transformers]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A circuit can be found by a procedure rather than by hand: score the edges or the nodes of a model's computational graph, keep the ones that the behaviour depends on, and judge the result against a circuit found by hand or by the faithfulness of what is kept.

**Automated circuit discovery** is the part of [[Circuits and mechanistic interpretability|mechanistic interpretability]] that turns the hand search for a circuit into a procedure over the model's computational graph. The hand search, as [[conmy2023towards]] describe it, has three steps: choose a behaviour, a dataset and a metric; choose a granularity and so a computational graph; and prune components and connections with patching experiments until the circuit is as small as it can be while the behaviour survives. The papers on this page automate the third step. They differ in how they score a candidate edge or node, by the measured effect of an intervention or by a gradient that approximates that effect, and in what they are judged by: the overlap of the circuit with one found by hand, or the faithfulness of the circuit they return.

```figure
id: circuit-found-by-pruning
title: A procedure prunes the edges of the model's graph until the behaviour is gone
about: A schematic of automated circuit discovery. The dots are the components of a model's computational graph and the lines the edges between them, as the article's Intuition draws them; the solid subgraph is the circuit, the part the procedure keeps because the behaviour depends on it, and a dashed edge is one it removed: the score of an edge is the change of the task metric when its activation on the clean prompt is replaced by its activation on the corrupted prompt, and its removed edges take their corrupted activations.
frame: 0 .. 12 | 0 .. 3.5
text: (1.2, 3.3) | the circuit | below
arrow: (0.9, 1.5) (3.6, 2.6) | | second
arrow: (0.9, 1.5) (3.6, 0.4) | | grey dashed
arrow: (4.2, 2.6) (6.9, 2.6) | | second
arrow: (4.2, 0.4) (6.9, 0.4) | | grey dashed
arrow: (4.2, 2.6) (6.9, 0.4) | | grey dashed
arrow: (7.5, 2.6) (10.2, 1.5) | | second
arrow: (7.5, 0.4) (10.2, 1.5) | | grey dashed
dot: (0.9, 1.5) | input | left
dot: (3.9, 2.6) | kept | above
dot: (3.9, 0.4) | removed | below
dot: (7.2, 2.6) | kept | above
dot: (7.2, 0.4) | removed | below
dot: (10.5, 1.5) | behaviour | right
```

## Intuition

A transformer's forward pass can be drawn as a directed acyclic graph: individual attention heads and MLPs read and write to a central communication channel, the residual stream, and the dependencies between them, as one node's output reaching another, are viewed as edges ([[syed2023attribution]], Section 2, following Elhage et al. 2021). [[conmy2023towards]] choose the nodes by the level of detail of the explanation they want: at a coarse level the interactions between attention heads and MLPs, and at a finer level the separate query, key and value activations of a head, the interactions between individual neurons, or a node for each token position (Section 2.2). A circuit is a subgraph of that graph, and the [[Circuit|definition of a circuit]] fixes what it means for the subgraph to be the one that carries the behaviour.

The importance of an edge is a causal notion: replace its activation on the clean prompt by the activation that it has on a corrupted prompt, run the model on, and measure how far the metric of the task moves ([[syed2023attribution]], Section 3.1). Measuring this for every edge is expensive, because each measurement is another forward pass, and GPT-2 small alone has 32,491 edges ([[hanna2024faithfulness]], Section 1). The hand search, as the paper describes it, typically starts at the output node, determines the important incoming edges, and then investigates all the parent nodes through those edges in the same way ([[conmy2023towards]], Section 2.3), and ACDC is the method that follows and automates that procedure.

The first of them, which [[conmy2023towards]] call ACDC, is the procedure below: it starts with the whole graph, visits the nodes from the output to the input, and removes an edge whenever removing it costs less than a threshold in KL divergence from the whole model.

![[Automatic Circuit DisCovery (procedure)]]

The threshold is the whole of the method's judgement. A small threshold keeps many edges and a large one keeps few, and the procedure returns one subgraph for each choice; [[conmy2023towards]] draw a curve over the thresholds when they compare the subgraph with a hand-found circuit (Section 4.1). The procedure also inherits the corrupted prompts of the task, because an edge that it has removed is replaced by its activation on the corrupted prompt, so the subgraph it returns is a subgraph for a particular corrupted distribution.

The second route, which [[syed2023attribution]] introduce, replaces the measurement by a linear approximation. The change in the metric is approximated by the first-order term of a Taylor expansion around the clean activation, and one backward pass gives the gradient for every edge at once, so the score of every edge costs two forward passes and one backward pass instead of one forward pass per edge (Section 3.2).

![[Edge attribution patching (procedure)]]

The two procedures do not return the same kind of object. ACDC returns a subgraph that a sequence of decisions produced and whose score is the KL divergence from the whole model; edge attribution patching returns the top edges of a ranking, and the ranking approximates the effect of activation patching under the task metric rather than the KL divergence that ACDC prunes against ([[syed2023attribution]], Sections 3.3 and 5.1). [[hanna2024faithfulness]] measure the faithfulness of the circuits that the gradient approximation returns, against activation patching rather than against ACDC.

## The smallest model that shows it

The methods are tested on models for which a circuit found by hand already exists, and GPT-2 small is the model of most of the work on this page: 12 layers with 12 heads per layer ([[wang2022interpretability]], Section 2), and 32,491 edges ([[hanna2024faithfulness]], Section 1). The task that the abstract of [[conmy2023towards]] reports is the Greater-Than task; Section 2 of the paper gives the example prompt "The war lasted from 1517 to 15", which the model completes with a two-digit year later than the one named, and the circuit that earlier work found by hand is the ground truth of the comparison (Section 4.1).

The smallest models on the page are the tiny transformers compiled with tracr that [[conmy2023towards]] also test, whose canonical circuits have 10 and 15 edges (Appendix I), and the largest are the Pythia models up to 12B parameters whose nodes [[kramar2024atp]] score (Section 4).

![[ACDC recovers the Greater-Than circuit from 68 of the edges of GPT-2 small]]

The procedure kept 68 edges out of 32,000, all of them edges of the hand-found circuit, and it recovered every component type ([[conmy2023towards]], Abstract). The answer is a sparse subgraph of a large graph, and the threshold is what sets its size.

The second application is the indirect object identification task, where the ground truth is the circuit of 26 attention heads that [[wang2022interpretability]] found, and where the comparison is drawn as a ROC curve over the thresholds of each method.

![[Automated circuit discovery recovers the IOI circuit better than baselines]]

[[syed2023attribution]] take up the same comparison on the same task, together with Docstring and Greater-Than: they draw the ROC curves of EAP against ACDC with the task metric and with the KL divergence, and report that EAP has the maximal area under the curve on IOI and on Greater-Than, while ACDC with the KL divergence does better on Docstring (Section 4.1). [[hanna2024faithfulness]] instead report precision and recall of EAP and EAP-IG against the hand-found circuits, on IOI and Greater-Than (Appendix B). The IOI comparison also shows the weakness that the later statements are about: the circuit is scored against an account that was itself found by hand, and the IOI recovery runs did not recover the negative heads of the circuit when they optimized for the logit difference ([[conmy2023towards]], Section 4.1).

## Formal statement

A method takes a computational graph and a task and returns a subgraph. The task, as [[conmy2023towards]] define it, is the first definition below: a set of prompts that elicit the behaviour and a set of corrupted prompts on which it is absent; the metric for the task is given with the dataset (Section 3, with Section 2.1). The definitions of the procedures are above, and the definition of a circuit is [[Circuit|the one of the hand-found circuits]] that they are compared with.

![[Clean and corrupted prompt pairs]]

A circuit is then scored by one of two quantities: the overlap of its edges with those of a circuit found by hand, which [[conmy2023towards]] turn into the area under a ROC curve by sweeping the threshold over a range (Section 4.1), or its faithfulness, which is the quantity below.

![[Faithfulness of a circuit]]

The first statement compares the edge attribution patching of [[syed2023attribution]] with the ACDC procedure of [[conmy2023towards]] on the two hand-found circuits of GPT-2 small and on the Docstring circuit of a 4-layer attention-only transformer, and finds that edge attribution patching is competitive with ACDC at a constant number of passes.

![[Edge attribution patching matches ACDC on hand-found circuits at a fraction of the cost]]

The next two statements are about the property that the gradient approximation was meant to preserve. EAP-IG replaces the gradient at the clean activation by the average of the gradients along the path from the corrupted to the clean input, which is not zero where the gradient at the clean input is ([[hanna2024faithfulness]], Section 3), and its circuits are more faithful than those of edge attribution patching on the tasks where the two differ.

![[Edge attribution patching with integrated gradients (procedure)]]

![[EAP-IG finds more faithful circuits than EAP]]

The faithfulness of a circuit is not what its overlap with a hand-found circuit measures, and the next statement records that the two come apart ([[hanna2024faithfulness]], Section 5).

![[Circuit overlap does not measure faithfulness]]

The last statement is about a different object. AtP* scores the nodes of the graph rather than its edges, and the method is a variant of attribution patching with two corrections: it recomputes the attention softmax for queries and keys, and it averages estimates over layers with one layer's gradient dropped ([[kramar2024atp]], Section 3.1).

![[Attribution patching with a query-key correction and gradient dropout (procedure)]]

![[AtP with a query-key correction and gradient dropout finds important nodes at lower cost]]

## Evidence and limits

The first limit is the standard against which the circuits are scored. The circuits that the methods are compared with were found by hand, and [[conmy2023towards]] say that such a circuit is likely to contain extraneous edges and to miss important ones, so that their "ground-truth" is not fully reliable and the strength of the conclusions of Section 4.1 is limited by it (Section 4.1), while [[syed2023attribution]] say that human-found circuits are imperfect and increase the noise of the measurement (Section 5.2). Both papers therefore measure the score against an account that is not itself exact, and [[conmy2023towards]] give a second measure that needs no such account: the KL divergence of the recovered circuit from the whole model on the Induction task, which they call an indirect measure that does not rely on the completeness or the correctness of previous works (Section 4.2).

The second limit is what a single metric can see. [[conmy2023towards]] report that every existing method optimizes a single metric, so that components which are actively harmful to the behaviour are systematically missed. The IOI recovery runs did not recover the negative heads when they optimized for the logit difference, and even when they optimized for low KL divergence the negative components were recovered only at very small thresholds (Section 4.1, and Appendix F.3, which adds that logit difference maximisation does not find the negative name mover heads at any threshold). The IOI statement above is the example: the recovery is better than the baselines and still misses the negative heads.

The third limit is robustness. [[conmy2023towards]] report that the behaviour of the algorithms is very sensitive to the corrupted distribution: ACDC does poorly on the two tracr tasks when the corrupted activations are used, and recovers those circuits perfectly at any threshold when the activations are patched with zeros (Section 4.1).

The gradient approximation buys its speed with accuracy. On the Docstring task, the coefficient of determination of the fit of the scores of edge attribution patching to those of activation patching is 0.27, and the line of best fit has gradient 0.531, so the approximation overestimates the effect by about a factor of two ([[syed2023attribution]], Section 5.1). Against circuits scored by activation patching, which both methods approximate, [[hanna2024faithfulness]] report that on IOI activation patching reaches a faithfulness above 0.8 where EAP and EAP-IG both plateau at 0.6, and that on Gender-Bias the underperformance of EAP and EAP-IG is smaller than EAP's alone and confined to circuits of 500 edges or fewer (Section 4.3).

The faithfulness of a circuit is not the same as its completeness, and the paper that defines it says so: measuring faithfulness ensures that a circuit strays little from the whole model's performance but does not guarantee that it is complete, that is, that it is missing no important component, even one that inhibits the model's performance ([[hanna2024faithfulness]], Section 6). The overlap and the faithfulness are two measures of two different things, and the statement above records that the overlap is no substitute for the faithfulness.

AtP* is not a circuit method. It scores nodes, and its cost is the number of forward passes needed to verify the nodes with the largest true effect ([[kramar2024atp]], Section 4.2). Its authors also report the evidence of Bricken et al. (2023) and Gurnee et al. (2023) that a decomposition into neurons does not correspond directly to a semantically meaningful decomposition, and that achieving one seems to require finding the right set of directions in neuron activation space, which they viewed as out of scope for the paper, and they point to sparse autoencoders as a method of finding such decompositions (Sections 5.1 and 5.2). What it shows is that the gradient approximation can be improved at the level of components; it does not run an edge-level circuit-recovery experiment, though Section 5.2 and Appendix C.2 generalise AtP* to edge attribution patching and compute its cost.

The experiments are on GPT-2 small, on a 4-layer attention-only transformer for the Docstring task ([[conmy2023towards]], Appendix H), on smaller transformers for the tracr tasks (Section 2.1), on Pythia models up to 12B parameters for the node-level method ([[kramar2024atp]], Section 4.1), and, for the edge-level experiments of [[hanna2024faithfulness]], on GPT-2 XL (1.5B parameters) and Pythia-2.8B (Appendix K), though only on the six tasks and at the edge counts they test.

## Relation to other ideas

Every method on this page is built on activation patching, the intervention that replaces one activation by its value on another input ([[syed2023attribution]], Section 3.1). See [[Activation patching]] for the primitive itself: ACDC automates a sequence of such interventions, and EAP, EAP-IG and AtP* replace the sequence by a gradient approximation of each one.

The circuits that the methods recover are the subject of [[Circuits and mechanistic interpretability]]: the account of indirect object identification in GPT-2 small, whose 26 attention heads are the ground truth for the IOI comparison, and the accounts of the Greater-Than and Docstring tasks that the other comparisons use ([[wang2022interpretability]]; [[conmy2023towards]], Section 2.1).

The nodes of the graph are components, not features. A feature is a direction in activation space in the sense of [[Sparse autoencoders]], which is the article on learning such directions from a model's activations. [[kramar2024atp]] report the evidence of Bricken et al. (2023) and Gurnee et al. (2023) that a decomposition of signals into neuron contributions does not correspond directly to a semantically meaningful decomposition, and that achieving such a decomposition seems to require finding the right set of directions in neuron activation space, which they viewed as out of scope for their paper, and they point to sparse autoencoders as a method of finding such decompositions (Sections 5.1 and 5.2). The procedures on this page score the components of the graph — heads, MLPs, neurons — and not such directions.

The procedures on this page return a subgraph and a score for it, and the papers judge the subgraph by its overlap with a circuit found by hand or by the faithfulness of what it keeps; none of them judges it by an account of why the circuit is the one that the model uses. [[conmy2023towards]] call that account the explanation of the circuit components, the step in which the researcher formulates and tests hypotheses about the function of each node of the subgraph, and their paper automates the step before it (Section 2.4). [[hanna2024faithfulness]] add that a faithful circuit may be incomplete and that testing completeness is costly, and that if manually found circuits are taken as complete circuits then overlap could be read as a measure of completeness rather than of faithfulness (Section 6).
