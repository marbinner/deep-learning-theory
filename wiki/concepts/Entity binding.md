---
type: concept
summary: How a language model keeps track of which attribute belongs to which entity in its context, by binding IDs, an ordering subspace and, on some tasks, direct binding.
home: "[[Interpretability]]"
prerequisites: ["[[Transformers]]", "[[Linear representation hypothesis]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In the pretrained language models where it has been measured, entity binding is carried by binding ID vectors added to entity and attribute activations — a pair of vectors for each shared ID — while a multiple-choice question-answering task studied with tulu-13b binds directly without binding IDs, and a low-rank direction that primarily encodes the ordering of entities is used as the prototype of binding IDs.

**Entity binding** is the problem a language model solves when a context describes several entities, each with an attribute, and a query about one entity must return that entity's attribute rather than another's. In a context such as "Alice lives in the capital city of France. Bob lives in the capital city of Thailand", the model must represent both `lives(Alice, Paris)` and `lives(Bob, Bangkok)` and return Bangkok when asked about Bob; [[feng2024binding]] call this the binding problem. It is distinct from recalling a fact from the model's weights, because the association exists only in the context and has to be held in the activations. The page collects the mechanism [[feng2024binding]] identify in the Pythia and LLaMA families, the ordering subspace [[dai2024representational]] localize in entity activations, the evidence from causal interventions on pretrained models, and the places where the sources report that binding works differently.

## Intuition

[[feng2024binding]] describe the idea by analogy with abstract labels. Give each entity-attribute pair an abstract binding ID that does not depend on the entity or attribute values; for a context with $r$ pairs these can be the indices $0,\dots,r-1$. Write the ID into the activations of both the entity token and its attribute token, alongside their values. To answer a query about an entity, look up the attribute whose activation shares the entity's binding ID and return it. The two tokens of a pair are bound by sharing an ID, not by sitting next to each other, so the mechanism predicts that the activations are factorizable, with the binding information of one pair localized at its two token positions, and position-independent, with the order of the activations carrying no binding information. [[feng2024binding]] test both predictions and find that the abstract IDs behave like vectors that add to the value vectors, so that subtracting one binding vector and adding another changes which attribute is bound to an entity.

[[dai2024representational]] look at the same behavior from the side of the entity activations. On an entity tracking task they find a low-rank subspace of entity activations whose first principal component increases from left to right with the ordering index of an entity in the context. Editing an entity's activation along that direction changes which attribute the model attaches to it, and a context where token positions are shifted or equalized while ordering is held fixed shows that the direction follows ordering rather than position.

## The smallest model that shows it

The smallest setting in [[feng2024binding]] is the capitals task with two entity-attribute pairs. The context gives two one-token names and two one-token countries, such as "Alice lives in the capital city of France. Bob lives in the capital city of Thailand", and the model is queried with each name and asked for its capital city. The task requires the model both to bind a person to a country and to retrieve the capital of that country from its weights. The paper defines its generalization as a [[Binding task]], runs it on LLaMA-30b unless stated otherwise, and estimates a model's belief on a context by the probability it puts on each attribute when queried with an entity.

The intervention that reveals the mechanism is causal mediation. Take the internal activations of a target context and of a source context; replace the activation slice of one token position in the target with the corresponding slice from the source, keeping all other positions fixed; then measure the log probabilities the model assigns to the candidate attributes for each query. On this two-pair capitals setting [[feng2024binding]] find that swapping an attribute activation from a second context changes the answer for its pair and leaves the other pair alone, swapping an entity activation changes which entity the answer is about, and moving the activations through each other's positions changes little. They then estimate the difference between the binding vectors of the two pairs by averaging, and add or subtract that difference at the entity or attribute positions to switch the binding.

The smallest setting in [[dai2024representational]] is an entity tracking task with seven pairs, where the context says which object is in each labelled box and the query asks what a box contains. The paper extracts the query activations of the entity tokens from Llama2-7B, applies PCA to a matrix of 1000 such activations, and finds an ordering direction whose value orders the entities by their left-to-right index. Editing the leftmost entity's activation along this direction by one step makes the model name the attribute of the second pair, and by two steps the attribute of the third pair.

## Formal statement

[[feng2024binding]] define the task and the mechanism as follows.

![[Binding task]]

![[Binding ID mechanism]]

[[feng2024binding]] test two consequences of the mechanism on LLaMA-30b by the causal interventions above. The first says that swapping the activation of one entity or attribute changes only that pair's binding; the second says that moving the positions of the entity or attribute activations leaves the binding nearly unchanged.

![[Entity and attribute activations are factorizable]]

![[Swapping activation positions leaves binding unchanged]]

On the two-pair capitals task [[feng2024binding]] then show that the binding functions are additive at the level of difference vectors: adding a binding difference to the attribute activations or to the entity activations reverses the binding, applying both cancels, and random vectors of the same size do nothing.

![[Binding ID vectors add to entity and attribute activations]]

Varying the candidate binding vectors across linear combinations of two difference vectors, [[feng2024binding]] show that linear combinations are themselves valid binding IDs, with nearby vectors confused and distant ones distinguished, which the paper calls a binding subspace with a metric.

![[Binding ID vectors form a continuous subspace with a metric]]

[[feng2024binding]] next test whether binding vectors are specific to the capitals task or to a model family. Difference vectors computed on one binding task often restore accuracy when applied to another, and mean interventions produce the expected cyclic shift on most tasks across models and tasks, with the effect stronger in larger models.

![[Binding vectors transfer across tasks]]

![[Binding ID interventions work across models and tasks and strengthen with scale]]

The mechanism is not universal in the account of [[feng2024binding]]. On a multiple-choice task with the options placed before the review, that paper finds activations that bind the option text directly to its label rather than through an abstract binding ID.

![[Multiple-choice binding task]]

![[Direct binding]]

![[Multiple-choice questions use direct binding instead of binding IDs]]

[[dai2024representational]] study an entity tracking task and localize a low-rank ordering direction in entity activations. Their definition of the task and subspaces, and the interventions that show the direction affects binding without being token position, follow.

![[Entity tracking task]]

![[Ordering ID subspace]]

![[Intervening along the ordering subspace swaps the bound attribute]]

![[The ordering subspace tracks entity order rather than token position]]

## Evidence and limits

The evidence on this page is empirical: causal interventions on activations of pretrained models, not theorems about what a trained transformer must do. [[feng2024binding]] run their main analyses on LLaMA-30b for the capitals task with two pairs, use LLaMA-13b for the geometry experiments, and compare the Pythia and LLaMA families for generality; the activations they intervene on include the token after an entity token, because the paper finds that both carry the binding information. Their multiple-choice result uses one instruction-tuned model, tulu-13b, and LLaMA-30b does not solve the option-first format at all. Their account of the geometry suggests attention heads that compare binding ID vectors through a quadratic form, but the paper calls that a speculation rather than a measured circuit.

The interventions also have qualifications that the papers state. [[feng2024binding]] find a small position-dependent bias in the mean log probabilities, which raises the probability of attributes shifted to later positions regardless of which entity is queried; they treat it as an artifact of positional bias and calibrate it away with median-calibrated accuracy, leaving a deeper account of it to future work. On the bios task the attributes are several tokens long, so the attribute intervention need not work as it does for one-token attributes. The paper argues in an appendix that factorizability and position independence together imply the binding ID mechanism, but the argument is informal, and the experiments test the two properties separately on a small number of tasks.

[[dai2024representational]] likewise state limits of their measurements. They analyze synthetic entity tracking data, not natural text; they study predicting an attribute from an entity rather than inferring an entity from an attribute; they analyze query activations rather than context activations; and they infer a change of binding ID from the model output rather than observing the binding ID directly. They find that the ordering direction is mainly an ordering signal rather than the binding relation itself, because its correlation with the entity-attribute pairing remains strong when relation words are replaced by unrelated text, and they have not identified the circuit that produces or uses it. Their paper reports the ordering direction on Llama2-7B, Llama3-8B, Qwen1.5-7B, Pythia-6.9B and the fine-tuned Float-7B, and their principal analysis is on Llama2-7B.

## Relation to other ideas

- **Linear representation.** [[feng2024binding]] find that binding IDs are vectors which add to entity and attribute representations, an instance of the [[Linear representation hypothesis]]; the subspace of valid binding vectors and its metric extend the picture to a geometric structure on those directions.
- **Circuits and interventions.** The experiments use causal intervention on internal activations, the same family of methods as [[Activation patching]] and the circuits collected on [[Circuits and mechanistic interpretability]]; [[feng2024binding]] do not identify a circuit, and [[dai2024representational]] leave the circuit that produces or uses the ordering subspace open. The wiki's pages on [[Indirect object identification]] and [[Induction heads]] analyze circuits for other tasks.
- **Other binding-related ideas.** The wiki's page on the [[Reversal curse]] describes a failure of models trained on facts in one direction to answer in the other; the results on this page concern binding of entities and attributes within a context, and [[feng2024binding]] do not test the reversal curse.
- **What remains open.** [[feng2024binding]] present direct binding as an alternate mechanism identified on one multiple-choice task with tulu-13b, contrasting it with what the binding ID mechanism would predict. [[dai2024representational]] state that the mechanism generating the ordering direction and the circuit using it are not known, and that their analysis is on synthetic data. No result in the wiki shows whether the two mechanisms operate together in a larger model.
