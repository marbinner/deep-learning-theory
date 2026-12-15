---
type: assumption
summary: "The training patterns are independent standard Gaussian vectors and their labels are independent fair coin flips, so the labels carry no information about the inputs; the task is to store them."
axis: [data, target]
source: "[[malatesta2023high]]"
locator: "Section 1"
implies: ["[[Gaussian inputs with an isotropic covariance]]", "[[Binary labels in plus or minus one]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **storage problem on Gaussian patterns** is a training set of $n$ inputs $x_i \in \mathbb{R}^{d}$ drawn independently from $\mathcal{N}(0, I_d)$ and $n$ labels $y_i \in \{-1, 1\}$ drawn independently with $\mathbb{P}(y_i = 1) = \mathbb{P}(y_i = -1) = \frac{1}{2}$, independently of the inputs. Because the labels are independent of the inputs, no function of the input can predict them better than chance; the task is to find weights that reproduce the labels on the training set, not to generalize.

```quote
As usual in statistical mechanics, we consider the case of a synthetic dataset, where the patterns are formed by random i.i.d. $N$-dimensional Gaussian patterns $\xi_{i}^{\mu}\sim\mathcal{N}(0,1)$, $i=1,\dots,N$. [...] In real scenarios, sometimes data can be corrupted or the underline rule that generates the label for a given input is noisy. [...] The storage problem, describes the case of extreme noise in the dataset: $y^{\mu}$ is chosen to be $\pm 1$ with equal probability. As a matter of fact this makes the label completely independent from the input data.
```

## Remarks

- This is the extreme-noise limit of a classification problem: the label noise is maximal, and the only question is whether a consistent weight vector exists. The source contrasts it with the teacher-student setup, where a teacher generates the labels (source, Section 1).
- The patterns and the labels are drawn independently, so the condition fixes the data and the target together; it is one condition with two axes, not two conditions. It implies [[Gaussian inputs with an isotropic covariance]] and [[Binary labels in plus or minus one]], each read on its own axis.