---
type: result
summary: For a convex, smooth and Lipschitz loss, stochastic gradient descent with step sizes at most two over the smoothness constant is uniformly stable, with a stability parameter that grows only with the sum of the step sizes.
rigor: proved
kind: theorem
provenance: published
source: "[[hardt2016train]]"
locator: "Theorem 3.8"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Training set drawn independently from the data distribution]]", "[[Convex loss in the parameters]]", "[[Lipschitz loss in the parameters]]", "[[Lipschitz gradient of the loss on every example]]", "[[Step sizes at most two over the Lipschitz constant]]"]
independent-of: [target, architecture, initialization, regime]
quantity: ["[[Uniform stability parameter]]"]
about: ["[[Algorithmic stability]]"]
review: draft
---

Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] on a training sample $S$ of $n$ examples drawn i.i.d. from $\mathcal{D}$, with a batch of one example drawn uniformly at random at every step, for $T$ steps. Let the loss be [[Convex loss in the parameters|convex in the parameters]] and [[Lipschitz loss in the parameters|a loss whose gradient in the parameters is bounded]] for every example, let its gradient in the parameters be [[Lipschitz gradient of the loss on every example|a Lipschitz gradient in the parameters]], and let every step size obey [[Step sizes at most two over the Lipschitz constant|a step size at most two over that constant]]. Then the [[Uniform stability parameter|uniform stability parameter]] of the algorithm satisfies

$$\varepsilon_{\mathrm{stab}} \le \frac{2G^2}{n} \sum_{t \in [T]} \eta_t .$$

```quote
Assume that the loss function $f(\cdot\,;z)$ is $\beta$-smooth, convex
and $L$-Lipschitz for every $z.$
Suppose that we run SGM with step
sizes $\alpha_{t}\leq 2/\beta$ for $T$ steps.
Then, SGM satisfies uniform stability with

$$\epsilon_{\mathrm{stab}}\leq\frac{2L^{2}}{n}\sum_{t=1}^{T}\alpha_{t}\,.$$
```

```figure
id: convex-stability-bound
title: The upper bound on the uniform stability parameter of stochastic gradient descent against the number of steps *T*
about: The bound of Theorem 3.8 of Hardt, Recht and Singer, "Train faster, generalize better: Stability of stochastic gradient descent": the uniform stability parameter of stochastic gradient descent on a convex loss is at most twice the square of the bound on the gradient times the sum of the step sizes, divided by the number of examples. The sum is taken for a constant step size, so the bound is the straight line twice that product times *T* over *n*; it is drawn for *T* from 0 to 1000, with the gradient bound taken as 1, *n* = 100 and a step size *η* the reader can move from 0 to 1.
x: steps *T* | 0 .. 1000
y: stability bound | 0 .. 20
control: eta | step size *η* | 0 .. 1 step 0.05 | 0.1
control: n | number of examples *n* | 10, 50, 100, 500 | 100
series: bound | 2*eta*x/n
rule: y = 1 | the bound equals 1
```

> [!notation]
> - $T$ — the number of steps of the algorithm.



## Proof

In the source, in the proof of Theorem 3.8. It compares two runs of the algorithm on samples $S$ and $S'$ that differ in one example and bounds the distance between their parameters, $\lVert \theta_t - \theta_t' \rVert$, by the growth recursion of Lemma 2.5: with probability $1-1/n$ the two runs use the same example and the step is $1$-expansive by convexity and $\eta_t \le 2/\Lambda$ (Lemma 3.7), and with probability $1/n$ they use different examples, where each step is $\eta_t G$-bounded (Lemma 3.3). The recursion gains $2\eta_t G/n$ in expectation at each step, and telescoping gives an expected distance at the last step of at most $2G \sum_t \eta_t / n$; the loss is $G$-Lipschitz in the parameters, so the same bound holds for the loss.

## Remarks

- The source writes the step size `α_t`, the Lipschitz constant `L` and the smoothness constant `β`; the wiki writes $\eta_t$ and uses $G$ and $\Lambda$.
- The bound grows with the sum of the step sizes and not with their number alone; for a constant step size it is $2G^2 \eta T/n$, so it vanishes for $T$ growing slower than $n$, and it says nothing when $T = n$ or more.
- The result is in expectation over the sample and the algorithm. It bounds the stability parameter; with [[Uniform stability bounds the expected generalization gap]] it bounds the expected generalization gap by the same quantity.
- The source notes that the classical single-pass stochastic optimization bounds do not apply once an example is visited more than once, and that these stability bounds do.