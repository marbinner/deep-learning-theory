---
type: result
kind: theorem
rigor: proved
provenance: published
source: "[[ramsauer2021hopfield]]"
locator: "Theorem 3"
summary: A modern Hopfield network stores a number of random patterns on a sphere that grows exponentially with the dimension, with a constant above one for stated settings of temperature, radius and failure probability.
assumes: ["[[Modern Hopfield network]]", "[[Memory patterns on a sphere]]"]
independent-of: [target, objective, initialization, regime]
quantity: ["[[Storage capacity of an associative memory]]"]
models: ["[[Hopfield network]]"]
review: draft
---

Let the stored patterns of a [[Modern Hopfield network|modern Hopfield network]] be [[Memory patterns on a sphere|chosen at random on a sphere]] of radius $M$ in $\mathbb{R}^d$, and let $0 < \delta \le 1$ be a tolerated failure probability. Then with probability at least $1-\delta$ the number of patterns that the network stores is

$$P \ge \sqrt{\delta}\; c^{\frac{d-1}{4}},$$

where $c$ is a constant that the source defines from $\beta$, $M$, $\delta$ and $d$, and the theorem requires $c \ge (2/\sqrt{\delta})^{4/(d-1)}$. For $\beta = 1$, $M = \sqrt{d-1}$, $d = 75$ and $\delta = 0.001$ the constant is at least $1.3718$; for $\beta = 1$, $M = 3\sqrt{d-1}$, $d = 20$ and $\delta = 0.001$ it is at least $3.1546$. The number of stored patterns therefore grows exponentially with the dimension, in contrast with the constant count per unit of the binary Hopfield network.

```quote
We assume a failure probability $0<p\leqslant 1$ and randomly chosen patterns on the sphere with radius $M:=K\sqrt{d-1}$. We define $a:=\frac{2}{d-1}(1+\ln(2\beta K^{2}p(d-1)))$, $b:=\frac{2K^{2}\beta}{5}$, and $c:=\frac{b}{W_{0}(\exp(a+\ln(b))}$, where $W_{0}$ is the upper branch of the Lambert $W$ function (Olver et al., 2010, (4.13)), and ensure $c\geq\left(\frac{2}{\sqrt{p}}\right)^{\frac{4}{d-1}}$. Then with probability $1-p$, the number of random patterns that can be stored is
```

> [!notation]
> - $c$ — the base of the capacity bound: a constant defined from the inverse temperature, the pattern radius, the failure probability and the dimension.
> - $\delta$ — the tolerated failure probability: the bound holds with probability at least $1-\delta$.

## Proof

In [[ramsauer2021hopfield]], Theorem 3, proved in its appendix as Theorem A5. The source shows a master inequality for a pattern on the sphere to be a fixed point with a basin around it, evaluates it for a failure probability $\delta$, and inverts it to the bound on the number of patterns. The two settings quoted above are the worked cases of the theorem, in which the constant $c$ is evaluated.

## Remarks

- The theorem is about random patterns of equal norm, and "stored" has the precise sense of the source's Definition 1: each pattern has a single fixed point near it to which the points of a sphere around it converge, and the spheres of different patterns are disjoint.
- The count is not the number of patterns that can be stored at an arbitrary arrangement. The source also proves, for patterns placed at equal angular distance rather than drawn at random, counts of $2^{2(d-1)}$ and $2^{3(d-1)}$ for particular radii (Theorems A3 and A4).
- The two settings quoted are the dimensions the source evaluates, not a claim about every larger dimension: the constant $c$ is computed from $d$, and another dimension gets another value of it.
- The paper writes `N` for the number of patterns, which is $P$ here, `p` for the failure probability, which is $\delta$, and `K` for the ratio of the radius to $\sqrt{d-1}$, which this note does not name.
