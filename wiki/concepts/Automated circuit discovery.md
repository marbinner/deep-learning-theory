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

## Intuition

A transformer's forward pass can be drawn as a directed acyclic graph whose nodes are its attention heads, its MLPs and its token positions, and whose edges are the connections through which one component's output reaches another as a term of the residual stream ([[conmy2023towards]], Section 2.2; [[wang2022interpretability]]). A circuit is a subgraph of that graph, and the [[Circuit|definition of a circuit]] fixes what it means for the subgraph to be the one that carries the behaviour.

The importance of an edge is a causal notion: replace its activation on the clean prompt by the activation that it has on a corrupted prompt, run the model on, and measure how far the metric of the task moves ([[syed2023attribution]], Section 3.1). Measuring this for every edge is expensive, because each measurement is another forward pass, and GPT-2 small alone has 32,491 edges ([[hanna2024faithfulness]], Section 1). The hand search starts at the output and walks backwards, testing the edges into a node and keeping the ones that the behaviour needs ([[conmy2023towards]], Section 2.3), and the first automated method follows the same walk.

The first of them, which [[conmy2023towards]] call ACDC, is the procedure below: it starts with the whole graph, visits the nodes from the output to the input, and removes an edge whenever removing it costs less than a threshold in KL divergence from the whole model.

![[Automatic Circuit DisCovery (procedure)]]

The threshold is the whole of the method's judgement. A small threshold keeps many edges and a large one keeps few, and the procedure returns one subgraph for each choice; [[conmy2023towards]] draw a curve over the thresholds when they compare the subgraph with a hand-found circuit (Section 4.1). The procedure also inherits the corrupted prompts of the task, because an edge that it has removed is replaced by its activation on the corrupted prompt, so the subgraph it returns is a subgraph for a particular corrupted distribution.

The second route, which [[syed2023attribution]] introduce, replaces the measurement by a linear approximation. The change in the metric is approximated by the first-order term of a Taylor expansion around the clean activation, and one backward pass gives the gradient for every edge at once, so the score of every edge costs two forward passes and one backward pass instead of one forward pass per edge (Section 3.2).

![[Edge attribution patching (procedure)]]

The two procedures do not return the same kind of object. ACDC returns a subgraph that a sequence of decisions produced and whose score is the KL divergence from the whole model; edge attribution patching returns the top edges of a ranking, and the ranking approximates the effect of activation patching under the task metric rather than the KL divergence that ACDC prunes against ([[syed2023attribution]], Sections 3.3 and 5.1). [[hanna2024faithfulness]] measure the faithfulness of the circuits that the gradient approximation returns, against activation patching rather than against ACDC.

## The smallest model that shows it

The methods are tested on models for which a circuit found by hand already exists, and GPT-2 small is the model of most of the work on this page: 12 layers with 12 heads per layer ([[wang2022interpretability]], Section 2), and 32,491 edges ([[hanna2024faithfulness]], Section 1). The task that the abstract of [[conmy2023towards]] reports is the Greater-Than task, in which a prompt of the form "The war lasted from 1517 to 15" is completed by a two-digit year later than the one named, and the circuit that earlier work found by hand is the ground truth.

The smallest models on the page are the tiny transformers compiled with tracr that [[conmy2023towards]] also test, whose canonical circuits have 10 and 15 edges (Appendix I), and the largest are the Pythia models up to 12B parameters whose nodes [[kramar2024atp]] score (Section 4).

![[ACDC recovers the Greater-Than circuit from 68 of the edges of GPT-2 small]]

The procedure kept 68 edges out of 32,000, all of them edges of the hand-found circuit, and it recovered every component type ([[conmy2023towards]], Abstract). The answer is a sparse subgraph of a large graph, and the threshold is what sets its size.

The second application is the indirect object identification task, where the ground truth is the circuit of 26 attention heads that [[wang2022interpretability]] found, and where the comparison is drawn as a ROC curve over the thresholds of each method.

![[Automated circuit discovery recovers the IOI circuit better than baselines]]

That comparison is the one that [[syed2023attribution]] takes up; [[hanna2024faithfulness]] instead report precision and recall of EAP and EAP-IG against the hand-found circuits (Appendix B). It also shows the weakness that the later statements are about: the circuit is scored against an account that was itself found by hand, and the components that hurt the behaviour, such as the negative heads of the IOI circuit, are not among the edges that the search keeps when the metric is the logit difference ([[conmy2023towards]], Section 4.1).

## Formal statement

A method takes a computational graph and a task and returns a subgraph. The task, as [[conmy2023towards]] define it, is the first definition below: a set of prompts that elicit the behaviour and a set of corrupted prompts on which it is absent; the metric for the task is given with the dataset (Sections 2.1 and 3). The definitions of the procedures are above, and the definition of a circuit is [[Circuit|the one of the hand-found circuits]] that they are compared with.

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

The first limit is the standard against which the circuits are scored. The circuits that the methods are compared with were found by hand, and [[conmy2023towards]] say that such a circuit is likely to contain extraneous edges and to miss important ones (Section 4.1), while [[syed2023attribution]] say that human-found circuits are imperfect and increase the noise of the measurement (Section 5.2). The score is therefore measured against an account that is itself not exact, and the papers say so rather than treating the overlap as a proof that the circuit is the one the model uses.

The second limit is what a single metric can see. [[conmy2023towards]] report that every method it compares optimizes a single metric, so they systematically miss components that are actively harmful to the behaviour, such as the negative heads of the IOI circuit; the negative heads are recovered only at very small thresholds when the metric is the KL divergence. The IOI statement above is the example: the recovery is better than the baselines and still misses the negative heads.

The third limit is robustness. [[conmy2023towards]] report that the behaviour of the algorithms is very sensitive to the corrupted distribution: ACDC does poorly on the two tracr tasks when the corrupted activations are used, and recovers the circuit at any threshold when the activations are patched with zeros (Section 4.1). The choice of corrupted prompts is part of the task, and a method's score is a score for that choice.

The gradient approximation buys its speed with accuracy. On the Docstring task, the coefficient of determination of the fit of the scores of edge attribution patching to those of activation patching is 0.27, and the line of best fit has gradient 0.531, so the approximation overestimates the effect by about a factor of two ([[syed2023attribution]], Section 5.1). EAP-IG narrows the gap on the tasks where it is measured, but circuits scored by activation patching are still more faithful than either on the IOI and Gender-Bias tasks ([[hanna2024faithfulness]], Section 4.3).

The faithfulness of a circuit is not the same as its completeness, and the paper that defines it says so: a circuit can keep the model's performance while missing a component that inhibits it ([[hanna2024faithfulness]], Section 6). The overlap and the faithfulness are two measures of two different things, and the statement above records that the overlap is no substitute for the faithfulness.

AtP* is not a circuit method. It scores nodes, and its cost is the number of forward passes needed to verify the nodes with the largest true effect ([[kramar2024atp]], Section 4.2). Its authors also say that a decomposition into MLP neurons does not correspond to a semantically meaningful decomposition, and point to sparse autoencoders for one that might (Sections 5.1 and 5.2). What it shows is that the gradient approximation can be improved at the level of components; it does not test whether the improved scores recover a circuit of edges.

The experiments are on GPT-2 small, on a 4-layer attention-only transformer for the Docstring task ([[conmy2023towards]], Appendix H), on smaller transformers for the tracr tasks (Section 2.1), on Pythia models up to 12B parameters for the node-level method ([[kramar2024atp]], Section 4.1), and, for the edge-level experiments of [[hanna2024faithfulness]], on GPT-2 XL (1.5B parameters) and Pythia-2.8B (Appendix K), though only on the six tasks and at the edge counts they test. The largest model on which an edge-level circuit is reported is therefore Pythia-2.8B.

## Relation to other ideas

Every method on this page is built on activation patching, the intervention that replaces one activation by its value on another input ([[syed2023attribution]], Section 3.1). See [[Activation patching]] for the primitive itself: ACDC automates a sequence of such interventions, and EAP, EAP-IG and AtP* replace the sequence by a gradient approximation of each one.

The circuits that the methods recover are the subject of [[Circuits and mechanistic interpretability]]: the account of indirect object identification in GPT-2 small, whose 26 attention heads are the ground truth for the IOI comparison, and the accounts of the Greater-Than and Docstring tasks that the other comparisons use ([[wang2022interpretability]]; [[conmy2023towards]], Section 2.1). The interpretation of each component is a separate step, which [[conmy2023towards]] call explaining the circuit components and which their paper does not automate (Section 2.4).

The nodes of the graph are components, not features. A feature is a direction in activation space, and [[Sparse autoencoders]] is the article on learning such directions from a model's activations. [[kramar2024atp]] say that a decomposition into neurons does not correspond to a semantically meaningful decomposition, and that finding the right set of directions seems to require a method of that kind (Sections 5.1 and 5.2). A circuit discovery method that scores features rather than heads would be a different object from the procedures on this page.

What the methods do not give is an account of why the circuit is the one that the model uses. The procedures return a subgraph and a score for it, and the papers on this page test the subgraph by interventions and by faithfulness; the interpretation of the components, the claim that each of them computes a particular thing, is a separate step, which [[conmy2023towards]] call explaining the circuit components and which their paper does not automate (Section 2.4).