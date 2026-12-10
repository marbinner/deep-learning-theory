---
type: result
summary: One reverse pass computes the whole gradient of a scalar function at under six times the cost of evaluating it, and typically two to three times.
rigor: proved
kind: theorem
provenance: published
source: "[[baydin2018automatic]]"
locator: "Section 3.2"
about: ["[[Backpropagation]]"]
assumes: ["[[Objective is a composition of differentiable elementary operations]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
review: draft
---

Let $f : \mathbb{R}^{p} \to \mathbb{R}$ be a scalar function of $p$ variables, for a network its parameters, computed by a composition of differentiable elementary operations, and let $\mathrm{ops}(f)$ be the number of operations that evaluating $f$ takes. One pass of reverse-mode accumulation, which is [[Backpropagation (definition)|backpropagation]] when $f$ is the training objective of a network, computes the whole gradient $\nabla f = (\partial f / \partial \zeta_1, \dots, \partial f / \partial \zeta_{p})$ in at most

$$c \, \mathrm{ops}(f) \quad \text{operations, with } c < 6 \text{ and typically } c \in [2, 3],$$

where the forward accumulation of the same gradient takes $p$ passes at that cost. The number of passes therefore does not grow with the number of variables: one reverse pass costs the same multiple of the cost of the function for each output, so the ratio to a single forward pass is the number of outputs, which is one for a scalar objective.

```quote
An important advantage of the reverse mode is that it is significantly less costly to evaluate (in terms of operation count) than the forward mode for functions with a large number of inputs. In the extreme case of $f:\mathbb{R}^{n}\to\mathbb{R}$, only one application of the reverse mode is sufficient to compute the full gradient $\nabla f=\left(\frac{\partial y}{\partial x_{1}},\dots,\frac{\partial y}{\partial x_{n}}\right)$, compared with the $n$ passes of the forward mode needed for populating the same. [...] In general, for a function $f:\mathbb{R}^{n}\to\mathbb{R}^{m}$, if we denote the operation count to evaluate the original function by $\textrm{ops}(f)$, the time it takes to calculate the $m\times n$ Jacobian by the forward mode is $n\;c\;\textrm{ops}(f)$, whereas the same computation can be done via reverse mode in $m\;c\;\textrm{ops}(f)$, where $c$ is a constant guaranteed to be $c<6$ and typically $c\sim[2,3]$ (Griewank and Walther, 2008).
```

> [!notation]
> - $\mathrm{ops}(f)$ — the number of operations of evaluating the function $f$.
> - $c$ — the constant by which one pass of the reverse mode exceeds the cost of evaluating the function: below six, and typically between two and three.
> - $\zeta_j$ — a coordinate of the domain of $f$: the input or a parameter that the gradient is taken with respect to.

## Proof

The source states the count in Section 3.2 and attributes it to Griewank and Walther (2008), who prove it for a function given as a composition of elementary operations with known derivatives; the survey does not repeat the proof. The count is that of the graph: the forward pass evaluates every node once, and the backward pass evaluates the derivative of each edge of the graph once, so one reverse pass costs a constant multiple of the forward pass, while a forward pass computes the derivative with respect to one coordinate and $p$ of them are needed for the gradient.

## Remarks

- The source writes `n` for the number of inputs and `m` for the number of outputs, so its `m` is not the width of this wiki. In this wiki $p$ is the number of parameters at which the gradient is taken, and $m$ is the width of a layer.
- The bound is on the operation count of the graph and not on wall-clock time: an implementation may recompute part of the forward pass instead of storing it, which trades time for memory.
- The constant is that of the elementary-operation graph that the source counts: six is its worst case, and the constant of a given implementation is set by the operations it has and by the way the derivative of each is written.
