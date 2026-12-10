---
type: definition
kind: object
aliases: [SCM, Soft committee machine]
summary: A two-layer network whose second-layer weights are all fixed to one, so that only the hidden layer is trained and the output is the sum of the hidden activations.
axis: architecture
source: "[[goldt2020dynamics]]"
locator: "Section 2"
models: ["[[Committee machine]]"]
review: draft
---

A **soft committee machine** is a two-layer network in which every second-layer weight is fixed to one. With $M$ hidden units, an activation $g$ and hidden weights $w_m$, its output on an input $x \in \mathbb{R}^N$ is

$$f(x; w) = \sum_{m=1}^{M} g\left(\frac{w_m^\top x}{\sqrt{N}}\right),$$

and only the hidden weights $w_m$ are trained. It is the [[committee machine]] whose second layer is fixed, with the output weights of the units all equal to one.

```quote
We will first study networks where the second layer weights are fixed at $v^{*}_{m}=v_{k}=1$. These networks are called a Soft Committee Machine (SCM) in the statistical physics literature [...]
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here $K_1$ counts units, not a kernel.
> - $g$ — the activation function of the teacher and the student.

## Remarks

- The number of student units is written $K_1$ in this wiki, because $K$ is a kernel; here a network of $K_1$ units has $K_1$ hidden weights.
- The source writes the output of a unit $m$ with a local field it calls `ρ_m`, equal to $w_m^\top x / \sqrt{N}$, and its student has `K` units, so the sum runs to $K$. The definition above states the teacher's architecture; the student is the same kind of network with $K_1$ units.
- A soft committee machine is a [[two-layer network]] with a fixed, uniform second layer. Fixing the second layer removes the output weights from the training, so the model has no way to rescale the contribution of a unit; this is why its behaviour is a test of whether the hidden units themselves specialise to the teacher.

## See also

- [[Committee machine]] — the model in which the second layer is fixed but its weights need not all be one.
