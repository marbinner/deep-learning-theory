---
type: open-problem
summary: Can quantities from a single training run certify that removing an example would increase a particular test loss after retraining?
home: "[[Open problems]]"
prerequisites: ["[[Influence functions and data attribution]]", "[[Empirical risk minimization]]"]
status: open
review: draft
---

> [!open]
> For a specified training procedure, when can one run certify the sign of the change in loss on one test example if one training example is removed?

## The question

Pick a training example and a test example. Fix the training algorithm, initialization, number of updates and order of the other examples. Specify how to handle the missing example in its minibatch. The quantity of interest is the test loss after training without that example minus the original test loss. A positive sign means that keeping the training example helped on this test example.

Can we give an interval for that change using the original run, without training the second model? A lower endpoint above zero certifies an increase. An upper endpoint below zero certifies a decrease. Otherwise the method can abstain. This is a way to make the question precise. The papers below do not state this version as a conjecture.

```figure
id: certifying-an-influence-sign
title: When does an interval certify the sign of a deletion effect?
about: Schematic intervals for the change in test loss defined on this page. Each dot is an estimate. Only intervals that exclude zero decide the sign. The three intervals illustrate the proposed criterion and are not measured data.
frame: 0 .. 14 | 0 .. 6.5
line: (8, 0.7) (8, 5.45) | | grey
text: (8, 5.93) | 0
text: (2, 5) | decrease
text: (2, 3.3) | undecided
text: (2, 1.6) | increase
line: (4.2, 5) (7, 5)
dot: (5.6, 5) |
line: (6.4, 3.3) (10.4, 3.3) | | grey
dot: (8.4, 3.3) | | grey
line: (8.9, 1.6) (12.8, 1.6) | | second
dot: (10.85, 1.6) | | second
text: (8, 0.37) | change in test loss
```

## What is known

[[hammoudeh2024training]] define [[Pointwise training data influence|pointwise influence]] for a fixed pair of examples. For a smooth, strongly convex objective, [[koh2017understanding]] calculate how the minimizer changes as the weight of the training point starts to change.

![[Upweighting a training example moves the minimizer by its influence function]]

Complete removal is a finite change. The next step in the calculation is an approximation.

![[The change in parameters from removing an example is linear in its influence]]

A second approximation converts this change in parameters to a change in test loss.

![[Influence function estimate of leave-one-out influence]]

The sign question requires control of the combined error. For instance, an estimate of a small decrease cannot certify a decrease if its error bound allows a larger change in the opposite direction.

## What a solution would have to show

- **Specify the comparison.** Training again from the original initialization, continuing from a fitted checkpoint and solving for an exact minimizer define different comparisons. State which one the interval covers.
- **Make the bound checkable.** Say which examples, gradients or checkpoints must be retained and how the cost per deletion compares with training again. A bound that needs the unknown retrained parameters cannot certify a prediction from the original run.
- **Measure how often it decides.** For a stated class of models and data, give conditions that put an endpoint strictly on one side of zero. In an experiment, report the fraction of pairs decided and the fraction of those decisions that disagree with retraining. Always abstaining would make no mistakes.

## Approaches tried

[[koh2017understanding]] differentiate the training objective at a fitted model. This supplies a local estimate. For a finite training run one must also account for how omitting an update changes later updates.

[[basu2021influence]] compare estimates across training examples with measured changes in test loss. In their small MNIST experiment the reference fits start from the trained parameters.

![[The accuracy of an influence estimate depends on the ridge penalty and the test example]]

Even a perfect ranking would leave the location of zero undetermined. Adding the same offset to every estimated change preserves the ranking and can reverse individual signs. A direct test would record the sign for each pair alongside the rank correlation.
