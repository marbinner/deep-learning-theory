---
type: open-problem
summary: "Which measurements at initialization determine the predictions a network will make on unseen inputs after fitting the training data?"
home: "[[Open problems]]"
prerequisites: ["[[Two-layer network]]", "[[Neural tangent kernel]]"]
status: open
review: draft
---

> [!open]
> How many initial time derivatives of a network's output must two training runs share to guarantee that their final predictions on an unseen input differ by less than a specified tolerance?

## The question

Fix the architecture, training sample, loss, optimization rule and a class of initializations. Compare two initializations with the same output function. Train each to interpolation, assuming both predictors converge. On a fixed input outside the sample, how far apart can their limiting predictions be?

Take a smooth network under [[Gradient flow (definition)|gradient flow]]. Match successive time derivatives of the output at initialization on every input. For a fixed tolerance, seek the least derivative order that bounds the worst possible disagreement as width increases. A second version allows one additional measurement, such as the largest initial output weight. How much can it reduce the required order?

```figure
id: initial-observations-final-predictions
title: What does matching early observations buy?
about: A schematic of the question. Both runs use the same example and training rule. The training targets agree by construction. The unknown is the gap between the final predictions on a second input. No measured trajectories are shown.
frame: 0 .. 16 | 0 .. 6
text: (2.5,5.4) | Initial observations
text: (8,5.4) | Training example
text: (13.5,5.4) | Unseen input
box: (0.5,3.1) (4.5,4.5) | matched | grey
box: (0.5,0.6) (4.5,2) | matched | grey
arrow: (4.6,3.8) (5.9,3.8) | | grey
arrow: (4.6,1.3) (5.9,1.3) | | grey
box: (6,3.1) (10,4.5) | fits the target | second
box: (6,0.6) (10,2) | fits the target | second
box: (11.5,3.1) (15.5,4.5) | prediction A
box: (11.5,0.6) (15.5,2) | prediction B
line: (13.5,2) (13.5,3.1) | gap? | right
```

It matters which future experiment the measurements should predict. One can fix a single training schedule or require agreement under a whole family of interventions.

![[Predictive equivalence of learning states]]

The derivative question fixes one schedule. It is a proposed problem, with no claim that the papers below conjecture a particular answer.

## What is known

In a particular infinite-width limit the kernel at initialization governs the training dynamics on a fixed time interval.

![[The neural tangent kernel stays constant during training in the infinite-width limit]]

The order of limits matters here. The question asks about training to convergence at each finite width. It also asks how much information is needed when the kernel changes along the trajectory.

![[Neural tangent hierarchy]]

The higher-order kernels take several inputs. Time derivatives observed on a single run combine those inputs using that run's residuals. A bound using the whole hierarchy therefore needs an additional argument before it can answer the derivative question.

## What a solution would have to show

An upper bound must control every pair of admissible initializations with the same observations. A lower bound must exhibit a pair that agrees to the proposed order but yields separated final predictions. State whether observations are exact or noisy, whether the guarantee holds for every initialization or with high probability, and whether the probe input is fixed before training.

A next case is two nonorthogonal training inputs with different labels. Can one still control the prediction gap from a bounded number of derivatives and a few exceptional units when the two training residuals change direction relative to one another?

## Approaches tried

- **Freeze the kernel.** [[jacot2018neural]] (Theorem 2) controls kernel drift in a wide-network limit. Passing to the end of training requires control of the remaining trajectory.
- **Track more kernels.** [[huang2020dynamics]] (Section 2, especially Theorem 2.6 and Equation 2.11 in the arXiv version) studies finite truncations and describes how to include a new test point. The required order depends on which kernel data are available and on the time interval.
- **Specify future tests.** [[wang2026fiber]] (Section 2) compares states by their responses to future protocols. Finding a small collection of initial measurements that decides agreement for a chosen network remains a separate task.
