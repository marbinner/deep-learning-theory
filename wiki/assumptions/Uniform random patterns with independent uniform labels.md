---
type: assumption
summary: "The patterns are drawn independently and uniformly from the Boolean cube or from the sphere, and their labels are independent fair coin flips, so the task is to store them."
axis: [data, target]
source: "[[xu2025storage]]"
locator: "Section 2"
review: draft
---

The **storage problem on uniform random patterns** is a training set of $n$ inputs $x_\mu \in \mathbb{R}^{d}$ drawn independently and uniformly either from the Boolean cube $\{+1,-1\}^{d}$ or from the $d$-dimensional sphere centered at the origin, together with $n$ labels $y_\mu \in \{-1, +1\}$ drawn independently and uniformly, independently of the inputs. Because the labels are independent of the inputs, no function of the input can predict them better than chance; the task is to find a weight vector that reproduces every label on the training set, not to generalize.

```quote
As a general setting, let us suppose a situation where for each of $P$ input vectors $\bm{x}_{\mu}$ of $N$-dimension ($\mu=1,\ldots,P$), which are assumed to be sampled independently and uniformly from $\{+1,-1\}^{N}$ or the $N$-dimensional sphere centered at the origin, binary label $y_{\mu}$ is assigned independently and uniformly from $\{+1,-1\}$.
```

> [!notation]
> - $\mu$ — an index over the training patterns; $x_\mu$ is input pattern $\mu$, drawn independently and uniformly from the Boolean cube or from the sphere, and $y_\mu$ its label, drawn independently and uniformly from $\{-1, +1\}$ independently of the input.

## Remarks

- This is the storage problem of the variable-selection result [[Optimal variable selection raises the perceptron storage capacity above the Cover-Gardner capacity]]: the source draws its patterns and labels this way (Section 2), for both the Boolean and the spherical variant.
- It differs from [[Storage problem on Gaussian patterns]] in the input distribution: Gaussian patterns are not uniform on the cube or the sphere, and uniform patterns are not Gaussian. The labels are drawn the same way in the two conditions: independent fair coin flips, independent of the inputs.
- The patterns and the labels are drawn independently, so the condition fixes the data and the target together; it is one condition with two axes, not two conditions.