---
type: hub
aliases: [Scale and emergence in deep learning]
summary: How does a network's behaviour change with model size, data and compute, and why do new abilities appear?
symbol: '\infty'
---

Much of the progress in deep learning has come from making models and datasets larger, and the results are strikingly regular: loss falls as a power law, and some abilities appear only beyond a certain scale. This hub covers scaling laws and their theory, abrupt transitions, learning from context instead of from weight updates, and the theory of pretraining, transfer and language modelling.

## Scaling laws

- [[Neural scaling laws]] — test loss falls as a power law in data, parameters and compute over many orders of magnitude.
- [[Theory of neural scaling laws]] — solvable models that derive the exponents from the spectrum of the data and the structure of the task.
- [[Phase transitions in learning]] — sharp changes in generalization as the amount of data or the size of the model crosses a threshold.
- [[Overparameterization]] — having far more parameters than training examples, and why it helps instead of hurting.
- [[Data-constrained scaling laws]] — how repeated epochs of limited data trade against parameters.
- [[Scaling laws for transfer]] — how the benefit of pretraining for fine-tuning scales with model size and data.
- [[Scaling laws for mixture of experts]] — how the loss of sparse models scales with the number of experts and the active parameters.
- [[Test-time compute scaling]] — how performance scales with the compute spent at inference, by sampling, search or longer reasoning.
- [[Scaling laws for precision]] — how the numerical precision of training and inference enters the scaling of the loss.
- [[Scaling of hyperparameters]] — how the optimal learning rate and batch size change with model size and data.
- [[Data pruning and scaling laws]] — pruning the training data to beat power-law scaling.
- [[Distillation scaling laws]] — how the loss of a student scales with the compute given to it and to its teacher.
- [[Task time horizons]] — the length of the tasks that a model completes, measured by the time they take a person, and how it has grown from model to model.

## Emergence

- [[Emergent capabilities]] — abilities that appear abruptly as scale grows, and the argument that some of this is an artefact of the metric.
- [[Abrupt transitions in training]] — long plateaus followed by sudden drops in loss, as a capability switches on.
- [[Grokking]] — generalization that arrives long after the training data has been fitted.
- [[Emergence as a metric artifact]] — the argument that sharp emergence comes from discontinuous metrics.
- [[Theory of skill emergence]] — a statistical model in which a lower loss implies competence on combinations of skills that the data rarely shows together.

## In-context learning

- [[In-context learning]] — a trained sequence model learns a new task from examples in its input, with no weight updates.
- [[In-context learning of function classes]] — transformers trained on prompts drawn from a function class match the optimal estimator for that class.
- [[In-context learning as gradient descent]] — constructions and evidence that attention layers implement steps of gradient descent on the examples in the prompt.
- [[In-context learning as Bayesian inference]] — in-context prediction as implicit posterior inference over the tasks seen in pretraining.
- [[Induction heads]] — an attention circuit that completes repeated patterns, whose formation coincides with a jump in in-context ability.
- [[In-context versus in-weights learning]] — properties of the training distribution decide whether a model learns from context or memorizes in its weights.
- [[Many-shot in-context learning]] — in-context learning with hundreds or thousands of examples.
- [[In-context reinforcement learning]] — a sequence model improves its policy within its context, by trial and error and with no change of its weights.

## Pretraining, transfer and language models

- [[Representation learning for transfer]] — when a representation learned on many tasks provably reduces the samples needed for a new one.
- [[Fine-tuning theory]] — why adapting a large pretrained model with little data generalizes, and when it distorts pretrained features.
- [[Low-rank adaptation]] — what restricting weight updates to low rank can express, and how such updates train.
- [[Task arithmetic and model merging]] — adding and subtracting weight differences to combine or remove abilities, and why this works.
- [[Next-token prediction]] — what the autoregressive objective forces a model to learn.
- [[Tokenization]] — what theory says about splitting text into tokens, and how the choice of tokens changes what a language model can learn and how fast.
- [[Hallucination and calibration]] — a statistical argument that a calibrated language model must sometimes state falsehoods.
- [[Length generalization]] — when a sequence model trained on short inputs extrapolates to longer ones.
- [[Compositional generalization]] — combining known parts in new ways, and where transformers fail at it.
- [[Chain-of-thought expressivity]] — how emitting intermediate tokens enlarges the class of problems a fixed-depth transformer can solve.
- [[Error accumulation in autoregressive generation]] — errors of next-token prediction compound over a long generation.
- [[Overtraining small models]] — training past the compute-optimal point to lower the cost of inference.
- [[Language generation in the limit]] — whether an algorithm that sees strings of an unknown language can eventually produce only new valid strings, and what that costs in breadth.
- [[Knowledge capacity of language models]] — how many bits of factual knowledge a language model stores for each parameter, and what the count depends on.
