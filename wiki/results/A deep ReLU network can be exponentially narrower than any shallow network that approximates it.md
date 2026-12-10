---
type: result
summary: For every depth k there is a function computed by a ReLU network of k cubed layers and constant width that no network of k layers approximates in L1 on the cube unless it has exponentially many nodes.
rigor: proved
kind: theorem
provenance: published
source: "[[telgarsky2016benefits]]"
locator: "Theorem 1"
assumes: ["[[Sawtooth function]]", "[[Semi-algebraic gate]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation]]"]
review: draft
---

Let $k \ge 1$ and $d \ge 1$ be integers, and let $h$ be the [[Sawtooth function|triangle wave]]. Then there is a function

$$f^\star(x) = h^{\circ (k^3 + 4)}(x_1), \qquad x \in [0,1]^d,$$

computed by a network of ReLU gates with $2k^3 + 8$ layers, $3k^3 + 12$ nodes and $4 + d$ distinct parameters, such that every function $f$ satisfies

$$\int_{[0,1]^d} \lvert f^\star(x) - f(x) \rvert \, \mathrm{d}x \ge \frac{1}{64}$$

whenever $f$ is computed either by a network of $(\alpha,\beta)$-[[Semi-algebraic gate|semi-algebraic]] gates with at most $k$ layers and at most $2^k/(T\alpha\beta)$ nodes, or by a linear combination of at most $T$ decision trees, each with at most $2^{k^3}/T$ nodes.

```quote
Let any integer $k\geq 1$ and any dimension $d\geq 1$ be given.
There exists $f:\mathbb{R}^{d}\to\mathbb{R}$ computed by a neural network with standard ReLU gates
in $2k^{3}+8$ layers, $3k^{3}+12$ total nodes, and $4+d$ distinct parameters
so that

$$\inf_{g\in\mathcal{C}}\int_{[0,1]^{d}}|f(x)-g(x)|dx\geq\frac{1}{64},$$

where $\mathcal{C}$ is the union of the following two sets of functions.

- •

Functions computed by networks of $(t,\alpha,\beta)$-semi-algebraic gates
in $\leq k$ layers and $\leq 2^{k}/(t\alpha\beta)$ nodes.
(E.g., as with standard ReLU networks
or with convolutional neural networks with standard ReLU and maximization gates; cf. Section 2.)

- •

Functions
computed by linear combinations of $\leq t$ decision trees
each with $\leq 2^{k^{3}}/t$ nodes.
(E.g., the function class used by boosted decision trees;
cf. Section 2.)
```

## Proof

In the source, Section 3, in three steps. A network with few layers has few oscillations: the number of intervals on which its classifier is constant along any line grows only polynomially in the total number of nodes for a fixed depth, and exponentially in the depth (Lemma 8). A network with many layers can have many oscillations: the $k$-fold composition of the triangle wave has $2^{k-1}$ teeth (Lemma 17 and Corollary 15). A function with many oscillations is far in $L^1$ from one with few, by a counting argument over the intervals on which the two classifiers disagree (Lemma 7). Taking $h^{\circ(k^3+4)}$ and averaging over lines gives the constant $1/64$.

## Remarks

- The statement gives the network part of the class of the source and keeps the decision trees: the bound of the source is for the union of the two, so it holds for each part. The source's class of gates includes the ReLU, the maximization gate, indicator gates and piecewise-polynomial gates, so the separation also holds against convolutional networks with ReLU and max gates, sum-product networks and boosted decision trees (its Lemma 6).
- The error is measured in $L^1$ on the cube, not in $L^2$ under a distribution: the statement is about functions, and no data distribution enters it. This is the sense in which the result is independent of the data.
- The target depends on the first coordinate only, and the proof averages over the other coordinates. The depth of the deep network is cubic in the depth of the shallow one, so the separation is between $k$ and $k^3$ layers, not between $k$ and $k+1$.
- The statement is about which functions exist. It says nothing about whether gradient descent on a deep network finds the weights that compute $f^\star$, and the target's Lipschitz constant is $2^{k^3+4}$, so it is a very rough function.
- The same paper proves the complementary limitation: a network with few layers and few parameters realizes few labellings of a set of points, so on random labels it errs on at least a quarter of them with high probability (Theorem 2). Depth helps representation without making a small network able to fit arbitrary labels.
