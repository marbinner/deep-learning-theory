---
type: hub
aliases: [Interpretability of neural networks]
summary: What algorithms do trained networks implement, and how can they be read off the weights and activations?
symbol: '\sum_i z_i d_i'
---

Mechanistic interpretability treats a trained network as a program to be reverse-engineered: it looks for the variables the network represents, the directions in activation space that carry them, and the circuits of weights that compute one from another. Its findings are mostly empirical, but they are facts that a theory of deep learning has to explain, and some of them, such as superposition, now have solvable models of their own. This hub collects how networks represent features, the methods that decompose activations and weights into parts, the circuits found with them, and what those methods can and cannot show.

## Representations

- [[Linear representation hypothesis]] — the claim that concepts are encoded as directions in activation space.
- [[Superposition]] — networks represent more features than they have dimensions by using almost-orthogonal directions.
- [[Polysemanticity]] (phenomenon) — single neurons respond to several unrelated features.
- [[Computation in superposition]] — how a network computes with more features than it has neurons, and what that costs in interference.
- [[Emergent world representations]] — sequence models trained on the outputs of a process build an internal model of its state.
- [[Universality in interpretability]] — the same features and circuits recur in models trained from different initializations and data.
- [[Platonic representation hypothesis]] — the conjecture that models trained on different data and modalities converge to a shared representation.
- [[Multidimensional features]] — features that occupy more than one direction, such as circles for periodic quantities, against the picture of one feature per direction.
- [[Belief-state geometry]] — the residual stream of a transformer trained on a hidden Markov process represents the observer's belief over the hidden states.
- [[Function vectors]] — a direction in activation space that carries a task demonstrated in the context and triggers the task when added elsewhere.
- [[Privileged basis]] — why the coordinate axes of some layers are meaningful and those of others are not.
- [[Concept erasure]] — removing the information about a concept that a linear readout could use, and what remains for a non-linear one.
- [[Unsupervised discovery of latent knowledge]] — finding without labels a direction that separates true statements from false ones, and what such a direction can be shown to track.
- [[Syntax in language model representations]] — whether the syntactic structure of a sentence can be read from a model's activations, and whether the model uses it.
- [[Concept activation vectors]] — directions in activation space that stand for a concept given by examples, and tests of how much a prediction depends on them.

## Decomposing activations and weights

- [[Sparse autoencoders]] — learning an overcomplete dictionary of sparsely active features from a model's activations.
- [[Sparse dictionary learning]] — recovering an overcomplete set of directions from their sparse combinations, the model behind sparse autoencoders.
- [[Transcoders and crosscoders]] — sparse dictionaries that replace a layer's computation, or that are shared across layers or models.
- [[Feature splitting and absorption]] (phenomenon) — a larger dictionary splits a feature into finer ones, and a general feature can be absorbed into specific ones.
- [[Evaluating sparse autoencoders]] — what reconstruction, sparsity and interpretability scores measure, and where they disagree.
- [[Parameter decomposition]] — decomposing the weights rather than the activations into mechanisms that each explain part of the computation.

## Circuits

- [[Circuits and mechanistic interpretability]] — reverse-engineering the algorithms inside trained networks, as an empirical source of facts for theory.
- [[Transformer circuits framework]] — reading an attention-only transformer as a sum of paths through the residual stream, with query-key and output-value circuits.
- [[Induction heads]] — an attention circuit that completes repeated patterns, whose formation coincides with a jump in in-context ability.
- [[Indirect object identification]] — the circuit of attention heads with which a small language model completes a sentence with the right name.
- [[Factual recall and model editing]] — where factual associations are stored in a language model, and whether editing those weights changes what it knows.
- [[Attribution graphs]] — tracing a model's computation on one prompt through a sparse replacement model.
- [[Automated circuit discovery]] — finding the subgraph of a network that is responsible for a behaviour by systematic intervention.
- [[Grokking]] — generalization that arrives long after the training data has been fitted.
- [[Entity binding]] — how a model keeps track of which attribute belongs to which entity in its context.
- [[Arithmetic in language models]] — the circuits and representations by which trained models add, compare and carry numbers.
- [[Circuits in vision models]] — curve detectors, frequency detectors and their wiring in convolutional networks: the first circuits that were read from weights.

## Methods and their limits

- [[Probing]] — training classifiers on activations to read out information, and what that does and does not show the model uses.
- [[Activation patching]] — replacing activations on one input with those from another to locate the components that matter.
- [[Attribution methods]] — gradient-based attributions of an output to inputs or components, and the conditions under which they mislead.
- [[Feature visualization]] — synthesizing the inputs that most excite a unit, and what such pictures do and do not show about what the unit computes.
- [[Logit lens and tuned lens]] — reading the intermediate states of the residual stream through the unembedding.
- [[Steering vectors]] — adding a direction to the activations to change a model's behaviour.
- [[Causal abstraction]] — when a high-level algorithm is a faithful description of what a network computes.
- [[Interpretability illusions]] (phenomenon) — findings of interpretability methods that look like mechanisms and are artefacts of the method.
- [[Faithfulness of chain of thought]] — whether the reasoning a model writes out reflects the computation that produced its answer.
- [[Model diffing]] — comparing the representations of two models, such as a base model and its fine-tuned version.
- [[Developmental interpretability]] — the study of how structure forms during training, through phase transitions of the loss landscape.
- [[Automated interpretability]] — explanations of features and neurons written and scored by language models.
- [[Linear probes]] — linear classifiers trained on activations to read out information.
- [[Causal scrubbing]] — testing a hypothesis about a circuit by resampling every activation that the hypothesis says does not matter.
- [[Attention as explanation]] — whether attention weights say which inputs a prediction depends on.
