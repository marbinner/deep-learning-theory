---
type: result
summary: At an interpolating minimum that is k-th order linearly stable, the 2k-th moment of a coordinate of the gradient of the model output on an example is at most 2^k times the batch size to the k minus one over the learning rate to the k.
rigor: proved
kind: theorem
provenance: published
source: "[[ma2021linear]]"
locator: "Theorem 2"
assumes: ["[[Interpolating minimum (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Squared loss]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
uses: ["[[Linear stability of a minimum under stochastic gradient descent]]"]
about: ["[[Linear stability of minima under SGD]]"]
review: draft
---

Let the model $f(x; \theta)$ have a scalar output, let $\theta^\star$ be an [[Interpolating minimum (definition)|interpolating minimum]] of the [[Squared loss|squared loss]] on $n$ examples, and let [[Stochastic gradient descent (definition)|stochastic gradient descent]] use a constant learning rate $\eta$ and batches of $B$ examples. Write

$$a_i = \nabla_\theta f(x_i; \theta^\star)$$

for the gradient of the model output at training example $i$, and $a_{i,j}$ for its $j$-th coordinate. If $\theta^\star$ is $k$-th order [[Linear stability of a minimum under stochastic gradient descent|linearly stable]], then for every $j \in \{1, \dots, p\}$

$$\frac{1}{n} \sum_{i=1}^{n} a_{i,j}^{2k} \le \frac{2^k B^{k-1}}{\eta^k} .$$

```quote
If a global minimum $W^{*}$ is $k^{\textrm{th}}$ order linearly stable for SGD with learning rate $\eta$ and batch size $B$, then, for any $j\in\{1,2,...,p\}$, we have

$$\frac{1}{n}\sum\limits_{i=1}^{n}\bm{a}_{i,j}^{2k}\leq\frac{2^{k}B^{k-1}}{\eta^{k}},$$

(18)

where $\bm{a}_{i,j}$ means the $j^{\textrm{th}}$ entry of $\bm{a}_{i}$.
```

> [!notation]
> - $a_i$ — the gradient of the model output with respect to the parameters at training example $i$ and the minimum.

## Proof

In the source, Appendix A.3. The exact condition for $k$-th order stability (its Theorem 1) is applied to the rank-one tensor formed by the $k$-fold product of a coordinate unit vector, whose Frobenius norm is one, and the resulting scalar inequality is combined with the elementary bound on a nonnegative number that the source proves as its Lemma 2, then averaged over the batches.

## Remarks

- The source writes the parameters as `W`, the minimum as `W^*`, the per-example gradient as `a_i`, and the number of parameters as the dimension `w` of `W` (with `p` in the index of the theorem). They are $\theta$, $\theta^\star$, $a_i$ and $p$ here.
- At an interpolation minimum of the squared loss the per-example gradient of the loss vanishes and the per-example Hessian is $H_i = a_i a_i^\top$, so the [[Interpolating minimum (definition)|interpolating minimum]] condition of the theorem is met automatically; the condition it adds is the squared loss and the vanishing residual.
- The bound grows with the batch size and falls with the learning rate: a minimum that is stable at a small learning rate may have larger per-example gradients, and a larger batch permits larger ones. For $k=1$ it is independent of the batch size, and summing over the $p$ coordinates gives $\frac{1}{n}\sum_i \lVert a_i \rVert^2 \le 2p/\eta$; at an interpolation minimum of the squared loss that left side is the trace of the Hessian in the source's convention, which the source calls the flatness. The source reads $k=1$ and $k=2$ as controlling the flatness and the non-uniformity of the minimum.
- The theorem is a necessary condition for linear stability, not a sufficient one: a minimum that meets the bound need not be stable, and the bound constrains the moments rather than the largest Hessian eigenvalue alone.
- The setting names no model, architecture or data distribution: the bound holds for any scalar-output model, any training sample and any number of parameters. The data and the target enter only through the per-example gradients.