---
type: result
summary: "A three-layer network trained online through 800 permuted MNIST tasks improves and then falls in accuracy across tasks, for a range of step sizes, widths and rates of task change."
rigor: empirical
provenance: published
source: "[[dohare2023maintaining]]"
locator: "Section 3, Figure 2"
assumes: ["[[Permuted MNIST]]", "[[Rectified linear activation]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
unreported: ["initialization"]
shows: ["[[Loss of plasticity]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A fully connected network with three hidden layers of 2000 [[Rectified linear activation|rectified]] units, trained online by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[cross-entropy loss]] through 800 [[Permuted MNIST]] tasks — one pass over each task's 60,000 images in random order, with no indication of the task change — first improves and then falls steadily in accuracy across tasks. The fall appears for a range of step sizes, for networks of 100, 1000, 2000 and 10,000 units per layer, and when the permutation changes after 10,000, 100,000 or 1,000,000 examples instead of after each task.

```quote
The first panel of Figure 2b shows the progression of performance across tasks for a network of with 2000 units per layer, and various values of the step-size parameter. Note that performance first increased across tasks, then began falling steadily across all subsequent tasks. [...] The loss of plasticity with continued training is most pronounced at the smaller network sizes, but even the largest networks show some loss of plasticity.
```

## Method

Each task is a fresh random permutation of the pixels of MNIST, applied to all of its 60,000 images, and there are about $10^{1930}$ permutations to draw from. The network has ten output units, one per digit, and is trained on the cross-entropy loss by stochastic gradient descent with no mini-batches, one example at a time. Accuracy is the percentage of a task's 60,000 images whose highest-scoring output is the correct digit, plotted against the task number. For the comparison across widths the runs last 150 tasks; for the comparison across rates of change they last 48 million examples, with the examples drawn at random with replacement from the current task. The weights are drawn from a Kaiming distribution, which the source names and does not specify further.

## Remarks

- The paper reports the pattern for a range of step sizes without listing them in this section; the values it plots are in the figure, and the appendix uses $0.003$ for the comparisons of methods.
- This experiment is the one that shows the fall without the privileged information of a task boundary: the network is not told when the permutation changes.
