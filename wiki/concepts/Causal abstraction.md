---
type: concept
summary: When a high-level algorithm is a faithful description of what a network computes, made precise by requiring that interventions on the network and on the algorithm have the same counterfactual effects.
home: "[[Interpretability]]"
prerequisites: ["[[Circuits and mechanistic interpretability]]"]
frameworks: []
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> A high-level causal model is a faithful description of a network when intervening on the network's representations has the same counterfactual effect as intervening on the model's variables, and causal abstraction is the theory that makes this condition precise and turns it into an experiment.

**Causal abstraction** is a theory of when one causal system is a faithful, higher-level description of another, applied by [[geiger2021causal]] and [[geiger2025causal]] to trained neural networks. The high-level system is an algorithm written over interpretable variables — a parse tree, a chain of arithmetic, a program — and the low-level system is the network. The theory does not stop at whether the algorithm predicts the network's outputs; it asks whether the algorithm and the network agree about what would happen under interventions. The answer is relative to an **alignment**, a statement of which variables of the algorithm correspond to which locations or directions in the network, so an analysis produces a hypothesis and a measurement, not a proof that the network uses the algorithm.

The account of explanation it builds on comes from the philosophy of causation, and the theory has been applied to deep learning models as well ([[geiger2025causal]], Section 1). [[beckers2019abstracting]] define a sequence of relations between causal models, ending with constructive abstraction, in which each variable of the high-level model is computed from a cluster of variables of the low-level one. [[geiger2025causal]] generalizes that theory to transformations that are not replacement of a mechanism, and argues that it gives a common language for the methods of mechanistic interpretability. What the theory adds to the practice of interpretability is a standard for what a mechanistic claim has to satisfy, and a way to compare two claims about the same network.

## Intuition

A trained network is not a black box in the sense of being unobservable. Every weight and every activation can be read, and every intervention on them can be run. [[geiger2025causal]] put the difficulty elsewhere: the low-level causal facts are all available, and they are too fine-grained to be an explanation, because they do not say which high-level quantities the network computes. An explanation at the level of an algorithm has to earn its place by agreeing with the network on counterfactuals, not only on the inputs it was tested on.

The test is an intervention. If a representation really carries the value of a high-level variable, then replacing it with the representation the network creates for another input should have the same effect as setting the high-level variable to its value for that other input. [[geiger2021causal]] call this an interchange intervention: a base input supplies the input, a source input supplies the value of the intervened variable, and the two models are compared on the counterfactual output. The high-level model is a constructive abstraction of the network when the two agree for every pair of inputs and every intervention.

Two things follow that are easy to miss. First, the alignment is part of the hypothesis: the same network can be described by many high-level models, and the theory says nothing about which one is right until an alignment is fixed. [[geiger2024finding]] make this the centre of their method, since a representation can be read in a basis that is not the basis of individual neurons. Second, information that a representation carries is not thereby information the network uses. [[geiger2021causal]] construct a network in which a probe reads a sum perfectly from a representation that has no causal effect on the output, and use it to argue that a probe alone cannot establish a mechanism.

## The smallest model that shows it

Take two booleans and the conjunction task. The high-level model has two input variables, two intermediate variables that carry the two arguments, and an output variable for their conjunction. [[geiger2024finding]] build a linear network for the same task whose hidden layer is a rotation of the inputs by 20 degrees, followed by a readout that sums the two coordinates and thresholds the sum. The network answers the task perfectly.

Now align the two intermediate variables with the two hidden units in the order the units appear. Under that alignment the interchange interventions disagree: the network's hidden coordinates mix the two arguments, so fixing one coordinate to its value for a source input does not fix one argument. [[geiger2024finding]] conclude that the high-level model is not a constructive abstraction of the network under this alignment, even though the network solves the task. The failure is not a fact about the network; it is a fact about the alignment.

Rotate the hidden representation by minus 20 degrees and align the two variables with the two rotated coordinates. Under that alignment the interventions agree exactly, and the high-level model is a constructive abstraction of the rotated network. [[geiger2024finding]] use this example for the point that a distributed representation is not a defect of the analysis: the alignment exists, in a basis that is not the basis of individual neurons. The smallest model therefore shows both halves of the idea at once — the counterfactual test, and the dependence of its outcome on the alignment.

A larger worked example makes the same point with a tree. [[geiger2025causal]] take the hierarchical equality task, in which the label is true when the first pair is equal exactly if the second pair is equal, and a handcrafted three-layer network that computes it. The high-level model computes the equality of the first pair, then of the second, then compares the two. The alignment puts each of the four input objects on a pair of input neurons, the two equality variables on four hidden units each, and the output on the two output neurons, and the paper reports that the network and the algorithm have the same counterfactual behaviour under every intervention in the domain.

## Formal statement

The theory of [[geiger2025causal]] needs four objects: a causal model, a relation between two of them, the intervention that tests the relation, and the number that grades it. Each is a definition of its own, and the article states them in that order.

A causal model is the high-level algorithm written as a set of variables with mechanisms, and the low-level network written the same way. The definition below is [[geiger2025causal]]'s, and it is the one the rest of the page uses.

![[Causal model (definition)]]

The relation is constructive abstraction. It says that the variables of the low-level model can be grouped into one cell per high-level variable, and that under the translation those cells induce, the two models agree on every low-level intervention that the translation carries to a high-level one. The definition is [[beckers2019abstracting]]'s, stated there for deterministic causal models with exogenous variables; the later papers apply it to deterministic networks.

![[Constructive abstraction]]

The intervention that tests the relation is the interchange intervention. It is the operation that [[geiger2021causal]] run on a network and on its high-level model, and [[geiger2025causal]] define it for any causal model.

![[Interchange intervention]]

No trained network is expected to agree on every intervention, so the relation is graded by the proportion on which the two models agree. That proportion is the interchange intervention accuracy of [[geiger2025causal]].

![[Interchange intervention accuracy]]

The alignment is the free parameter of the analysis, and finding it is a search. [[geiger2024finding]] replace the discrete search over hand-picked locations with a rotation learned by gradient descent, which is the definition below.

![[Distributed alignment search]]

## Evidence and limits

The largest application in these papers is the natural logic model of MQNLI. [[geiger2021causal]] take a dataset whose labels are computed by a tree-structured natural logic, align each non-leaf node of the tree with a location in a fine-tuned BERT model, and measure on how many examples the interchange interventions agree. The result is a partial abstraction, and the paper reports it as one.

![[A fine-tuned BERT model realizes the natural logic causal model on part of MQNLI]]

The second application replaces the hand search for an alignment with a learned rotation. [[geiger2024finding]] train a three-layer network on hierarchical equality, learn a distributed alignment to the tree-structured algorithm, and report an interchange intervention accuracy of one in the best setting, against 0.60 for brute-force search over localist alignments and 0.73 for the best localist alignment.

![[Distributed alignment search aligns a hierarchical equality network with a tree-structured algorithm]]

The limits are of three kinds. The first is the alignment: a high accuracy is evidence for the pair of model and alignment that was tried, and the paper's own check on a randomly initialized network shows that the accuracy can be raised by enlarging the representation, to 0.64 at 4096 hidden units, without the network computing the task ([[geiger2024finding]], Section 4.4). The second is the sample: [[geiger2021causal]] report the largest clique of examples on which the relation holds, so the claim is about that subset and not about the dataset. The third is the theory: constructive abstraction is all-or-nothing, and the graded version depends on a distance, a distribution over interventions and a statistic that the analyst chooses ([[geiger2025causal]], Section 2.4).

The relation is also not unique. [[geiger2025causal]] show that any alignment decomposes into marginalizing variables away, merging variables, and merging values, so fixing an alignment is a choice of which variables to drop, which to merge, and how finely to resolve their values. [[geiger2024finding]] compare the alternatives when they align the same network with two alternative high-level models and find the both-relations model best. A causal abstraction analysis is therefore an argument between hypotheses, not a measurement of one hypothesis in isolation.

## Relation to other ideas

Interchange intervention is the same operation that the interpretability literature calls activation patching. [[geiger2024finding]] say so directly, and [[geiger2025causal]] express activation and path patching, causal mediation analysis, causal scrubbing and causal tracing in the language of causal abstraction. What the theory adds to those methods is the high-level model that the patched quantities are supposed to realize, and the requirement that the intervention on the network correspond to an intervention on that model.

The contrast with probing is central to the method. A probe is trained on activations to predict a property, and it can succeed on a representation that the network does not use; [[geiger2021causal]] give an analytic example and report that probes find the natural logic relations at nearly every location they consider, while the interchange interventions find them at few. A probe result and an abstraction result therefore answer different questions, and the second is the one a mechanistic claim needs.

[[geiger2025causal]] model sub-circuit analysis as an abstraction by a three-variable causal model: an input variable, an output variable, and a binary variable that says whether the connections outside the circuit have been severed (Section 3.5.2). A circuit account and the accounts on this page are therefore two ways of writing the same kind of claim.

Distributed representations connect the theory to the rest of this hub. [[geiger2024finding]] learn alignments to subspaces rather than to neurons, and the paper's NLI experiment finds that an aligned relation decomposes into representations of the two words, while its hierarchical equality experiment finds relations that do not decompose into representations of the objects. [[geiger2025causal]] argue that the same language covers sparse autoencoders, whose features are distributed across overlapping sets of activations. Whether a feature found by a dictionary is a variable of a faithful high-level model is a question the theory can pose; the paper does not settle it.

What the page does not settle is which high-level model a network implements when several fit, and how large a sample the claim needs. [[geiger2024finding]] report the accuracy on the inputs of their experiments, and [[geiger2021causal]] report the largest subset on which the relation holds; neither paper states a bound for other inputs. The models are deterministic and carry no probability, but the graded relation is defined with a probability distribution over interventions and an expectation ([[geiger2025causal]], Definitions 45 and 53), so a statement about the distribution of the inputs themselves is not part of it.
