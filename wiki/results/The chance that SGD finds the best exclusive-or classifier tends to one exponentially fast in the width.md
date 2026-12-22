---
type: result
summary: "In the limit of high dimension and then low noise, SGD from a random start reaches a best classifier of the exclusive-or mixture with a probability that depends on the width alone: 3/32 at width four."
rigor: proved
kind: proposition
provenance: published
source: "[[benarous2022highdimensional]]"
locator: "Propositions 5.1 and 5.2; Eq. (5.2); Section 9.4"
assumes: ["[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]", "[[Fixed finite width]]", "[[Exclusive-or Gaussian mixture]]", "[[Two-layer network (definition)]]", "[[ReLU]]", "[[Binary cross-entropy loss]]"]
proof-uses: ["[[Closed summary statistics of online SGD converge to a stochastic differential equation]]"]
models: ["[[Two-layer network]]", "[[XOR Gaussian mixture]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Lottery ticket hypothesis]]"]
review: draft
---

Train both layers of a ReLU network with $m \ge 4$ hidden units by online SGD on the [[Exclusive-or Gaussian mixture]]. The loss is the cross-entropy plus the penalty $\tfrac{\lambda}{2}\lVert\theta\rVert^2$ with $0 < \lambda < 1/8$, and $\eta = c_\eta/d$. The second-layer weights start as independent $\mathcal{N}(0,1)$ variables and the first-layer weight vectors as independent $\mathcal{N}(0, I_d/d)$ vectors.

The second-layer weights, the overlaps of the hidden units with $\mu_1$ and $\mu_2$, and the inner products of the hidden units with each other follow a closed ordinary differential equation as $d \to \infty$. Take then the limit $\gamma \to \infty$ of vanishing noise in this equation. The probability that its solution converges to a stable fixed point, where the network is a best classifier, is

$$P_m = \frac{1}{2^m} \sum_{j=2}^{m-2} \binom{m}{j}\bigl(1-2^{1-j}\bigr)\bigl(1-2^{1+j-m}\bigr) = 1 - 4\left(\tfrac34\right)^m + 6\left(\tfrac12\right)^m - 4\left(\tfrac14\right)^m .$$

It is $3/32$ for $m = 4$ and tends to one exponentially fast in $m$. Otherwise the solution converges to an unstable fixed point, where the classifier has an error that does not vanish.

```quote
In this more generic setting, the probability of being in the ballistic domain of attraction of the stable fixed points (corresponding to the Bayes optimal classifiers) is
[...]
which goes to $1$ exponentially fast as $K$ grows.
```

> [!notation]
> - $P_m$ — the probability of reaching a best classifier at width $m$.

```figure
id: exclusive-or-width
title: Chance of reaching a best exclusive-or classifier against the width *m*
about: The formula of the statement, for widths from 4 to 32, drawn as a continuous curve through the values at whole numbers. It is the limit of high dimension and then of vanishing noise, and not a simulation.
x: number of hidden units *m* | 4 .. 32
y: probability of reaching a best classifier | 0 .. 1
series: probability | 1 - 4 * 0.75 ^ x + 6 * 0.5 ^ x - 4 * 0.25 ^ x
rule: y = 0.09375 | 3/32, the value at width 4
```

## Proof

Sections 9.1 to 9.4 of the source. In the limit equations the sign of a second-layer weight never changes. A unit with a positive weight turns toward $\mu_1$ or $-\mu_1$, and one with a negative weight toward $\mu_2$ or $-\mu_2$, each with probability one half from a random start. A best classifier needs at least one unit of each of these four kinds. The four kinds are equally likely, so $P_m$ is the probability that $m$ independent draws show all four, which gives the second form of the formula by inclusion and exclusion. The source gives the first form.

## Remarks

- For $\lambda > 1/8$ the only fixed point is the zero network (Proposition 5.2). For $m = 4$ and smaller $\lambda$ the fixed points form 39 connected sets, of which 24 are stable.
- The order of the limits matters: the dimension first, then the noise, then time. In simulations with $d = 500$, $\lambda = 0.1$ and four units, 500 runs of $100 d$ steps ended at the two kinds of points in the predicted proportions (Figures 9 and 10).
- A random start has overlaps of order $1/\sqrt d$ with the class means. In the limit they are zero, and there the equation without noise is discontinuous. The source reads each of them as a zero approached from above or from below, with probability one half each (Section 9.4).
- The source calls this a rigorous example of the lottery ticket hypothesis: a wider network has more tries at a good set of four units. The result says nothing about cutting the other units away and training again, which is how that hypothesis is tested in practice.
- The source writes the width as `K`, the dimension as `N` and the strength of the penalty as `α`.
