---
type: path
summary: "The power laws of the loss in model size, data and compute, what a limit on data changes, and whether abilities that appear suddenly are real."
prerequisites: []
review: draft
---

For a reader who trains language models and watches the loss fall as a power law, and wants to know what the regularity is made of: where the exponents come from, how the laws change when the data or the model's shape does, and whether the abilities that seem to switch on at a scale are in the models or in the way they are scored. At the end they will know the measured laws and the solvable models that derive their exponents, the three ways the laws have been extended — repeated data, sparse models, compute spent at inference — and both sides of the emergence debate, together with the two open problems the question leads to.

## Steps

1. [[Neural scaling laws]]: the phenomenon itself, the power laws of the test loss in parameters, data and training compute, what has been measured across domains and metrics, and the compute-optimal allocation studies that disagree about how to spend a budget.
2. [[Theory of neural scaling laws]]: the attempt to derive the exponents instead of fitting them, in solvable models where the exponent is the decay exponent of the kernel spectrum or the resolution of a data manifold, and the feature learning the derivations leave out.
3. [[Predicting scaling exponents from data]]: the open problem this leaves — deriving the exponent of a real task from a measurable property of the data, for a network whose features change during training.
4. [[Data-constrained scaling laws]]: what happens to the laws when the corpus stops growing, and repeated tokens and parameters beyond what the data supports turn out to be worth less than fresh ones.
5. [[Scaling laws for transfer]]: the benefit of pretraining measured in units of data, a power law in the low-data regime for one setting, and the reversal the paper observes when the fine-tuning data grows.
6. [[Scaling laws for mixture of experts]]: the same regularities for a routed model, which has two size axes — dense size and number of experts — and where the two fitted laws part about whether routing keeps its advantage at large size.
7. [[Test-time compute scaling]]: the inference-time counterpart, where the budget is spent on samples, search or revisions per problem, and a smaller model with a large budget can beat a larger one at the same compute.
8. [[Emergent capabilities]]: the reported jumps from chance to above random as scale grows, the fact that the cross-entropy loss improves where the metric stays at chance, and why the question is contested.
9. [[Emergence as a metric artifact]]: the argument that a nonlinear or discontinuous metric, and a test set too small to resolve a small error, turn a smooth fall in the loss into a sharp jump, with no change in the models.
10. [[Grokking]]: the same shape on the axis of training time rather than scale — generalization arriving long after the training data has been fitted.
11. [[Abrupt transitions in training]]: the training loss itself stuck at a plateau and then falling sharply, with the capability appearing at the drop, and no account in the wiki predicting the timing.
12. [[Origin of abrupt capability transitions]]: the open problem that collects the emergence question — whether the jump is in the model or in the measurement, and what sets its scale or its step.
