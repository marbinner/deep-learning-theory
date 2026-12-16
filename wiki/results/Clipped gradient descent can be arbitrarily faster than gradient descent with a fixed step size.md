---
type: result
summary: Under a curvature bound that grows with the gradient norm, clipped gradient descent reaches an approximate stationary point in a number of steps independent of the largest gradient, unlike gradient descent with a fixed step size.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2020why]]"
locator: "Theorem 3, Theorem 4 and Remark 5"
assumes: ["[[Curvature growing at most linearly with the gradient norm]]", "[[Objective bounded below by its smallest value]]", "[[The gradient norm is bounded on the sublevel set]]", "[[Gradient clipping (definition)]]"]
independent-of: [data, target, architecture, regime]
about: ["[[Gradient clipping]]", "[[Generalized smoothness]]"]
quantity: ["[[Gradient norm of the iterates]]"]
review: draft
---

Let the objective $\mathcal{L}$ be twice differentiable and bounded below by $L_\star$, let $F_0 = \mathcal{L}(\theta_0) - L_\star$, and let [[Curvature growing at most linearly with the gradient norm|its curvature grow at most linearly with the gradient norm]] with constants $L_0$ and $L_1$ on the set of parameters within distance one of the sublevel set of the initialization. Let the [[The gradient norm is bounded on the sublevel set|gradient norm be bounded by $M$ on that sublevel set]].

Then [[Gradient clipping (definition)|clipped gradient descent]] with step size $1/(10L_0)$ and clipping threshold $\min\{10L_0, L_0/L_1\}$ reaches a parameter whose gradient has norm at most $\varepsilon$ in at most

$$\frac{20 L_0 F_0}{\varepsilon^2} + \frac{20 \max\{1, L_1^2\} F_0}{L_0}$$

steps, a number that does not contain $M$. Gradient descent with any fixed step size, on the same class with $L_0 \ge 1$, $L_1 \ge 1$ and $M > 1$, needs at least

$$\frac{L_1 M (F_0 - 5\varepsilon/8)}{8 \varepsilon^2 (\log M + 1)}$$

steps. The ratio of the two grows without bound as $L_1 M$ grows, so clipped gradient descent can be arbitrarily faster than gradient descent with a fixed step size.

```quote
#### Theorem 3 .

Let $\mathcal{F}$ denote the class of functions that satisfy Assumptions 1, 2, and 3 in set $\mathcal{S}$ defined in (3). Recall $f^{*}$ is a global lower bound for function value. With $\eta_{c}=\tfrac{1}{10L_{0}},\gamma=\min\{\tfrac{1}{\eta_{c}},\tfrac{1}{10L_{1}\eta_{c}}\},$ we can prove that the iteration complexity of clipped GD (Algorithm 5) is upper bounded by

$$\frac{20L_{0}(f(x_{0})-f^{*})}{\epsilon^{2}}+\frac{20\max\{1,L_{1}^{2}\}(f(x_{0})-f^{*})}{L_{0}}\ \ \text{.}$$

The proof of Theorem 3 is included in Appendix C.

[...]

#### Theorem 4 .

Let $\mathcal{F}$ be the class of objectives satisfying Assumptions 1, 2, 3, and 4 with fixed constants $L_{0}\geq 1$, $L_{1}\geq 1$, $M>1$. The iteration complexity for the fixed-step gradient descent algorithms parameterized by step size $h$ is at least

$$\frac{L_{1}M(f(x_{0})-f^{*}-5\epsilon/8)}{8\epsilon^{2}(\log M+1)}.$$
```

> [!notation]
> - $F_0$ — the initial gap: the value of the objective at the initialization minus its smallest value.
> - $\varepsilon$ — the accuracy of the stationary point: the largest gradient norm that the run is required to reach.

## Proof

In the source, Theorem 3 is proved in Appendix C and Theorem 4 in Appendix D; Remark 5 puts the two bounds together. The upper bound is stated for the step size and threshold above, and the lower bound for the class with $L_0$, $L_1$ and $M$ fixed.

## Remarks

- The source writes the parameters as `x`, the objective as `f` and its smallest value as `f^*`, the step size as `η_c` and the clipping threshold as `γ`; this note writes $\theta$, $\mathcal{L}$ and $L_\star$, as the [[Notation]] does, and writes the initial gap $F_0$ and the accuracy $\varepsilon$. The source's threshold is the smaller of `1/η_c` and `1/(10L_1η_c)`, which at a step size of $1/(10L_0)$ is $\min\{10L_0, L_0/L_1\}$; the largest length of a clipped step is that threshold times the step size, not the threshold.
- The two algorithms are compared on the same class of objectives, but the lower bound for gradient descent allows any fixed step size, chosen with knowledge of the class; the comparison is therefore between the best fixed-step gradient descent and the clipped algorithm with the step size and threshold that the source sets from $L_0$ and $L_1$.
- The bound for clipped gradient descent does not depend on $M$, and that is the whole of the gain: on an objective whose gradient is large at initialization, the smoothness constant that a fixed step size must accommodate is $L_0 + L_1M$, while clipping measures the local smoothness at the current gradient.
- The statement is about reaching a small gradient norm, not about the objective value or the solution selected. The source reports experiments on an AWD-LSTM and a ResNet20 in which clipping accelerates the training loss (Section 5), which the page [[Gradient clipping]] reports as an observation rather than as part of this theorem.
