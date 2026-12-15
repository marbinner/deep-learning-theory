---
type: result
aliases: ["A deep convolutional network with zero padding and max pooling approximates a Holder target at the rate of depth squared over log depth to the minus two smoothness over the dimension"]
summary: A deep zero-padded convolutional network with max pooling approximates a smooth target on the unit cube at rate depth squared over log depth to the minus two smoothness over the dimension, up to a logarithmic factor, with O(L) parameters.
rigor: proved
kind: theorem
provenance: published
source: "[[lin2023optimal]]"
locator: "Theorem 2.1"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $r > 0$ be the smoothness index, $c_0 > 0$ the Hölder constant of the derivatives of order $r$, $s \ge 2$ the filter size and $M > 0$ the level at which both the target class and the network class are truncated. The distance in the uniform norm between the truncated class of targets of smoothness $(r, c_0)$ on the unit cube and the truncated class of deep convolutional networks with zero padding, max pooling, filter size $s$ and depth $L$ satisfies

$$C_1 (L\log L)^{-2r/d} \le \mathrm{dist} \le C_2 (L/\log L)^{-2r/d},$$

with constants $C_1, C_2$ depending only on $r$, $c_0$, $s$ and $d$. The class of networks has $O(L)$ free parameters, so the rate in the number of parameters is $(L^2/\log L)^{-r/d}$, which beats the rate $N^{-r/d}$ of shallow networks and the rate $L^{-r/d}$ stated earlier for zero-padded convolutional networks.

```quote
Let $r,c_{0}>0$, $s\geq 2$ and $M>0$. There holds

$$C_{1}(L\log L)^{-\frac{2r}{d}}\leq\mbox{dist}\left(Lip^{(r,c_{0})}_{M},\pi_{M}\Phi_{L,s}^{pool},L^{\infty}(\mathbb{I}^{d})\right)\leq C_{2}(L/\log L)^{-\frac{2r}{d}},$$

where $\pi_{M}\mathbb{A}=\{\pi_{M}f:f\in\mathbb{A}\}$ with $\pi_{M}f(x)=\mbox{sign}(f(x))\max\{|f(x)|,M\}$ denotes the truncation of the set $\mathbb{A}$, $C_{1},C_{2}$ are constants depending only on $r,c_{0},s,d$ and [...]
```

> [!notation]
> - $c_0$ — the constant of the Hölder condition on the derivatives of order $r$: the source writes the smoothness as $r = s + \mu$ with the Hölder exponent $\mu$; this wiki writes the index $r$ and keeps the constant $c_0$.
> - $C_1$, $C_2$ — the constants of the two-sided bound, depending only on $r$, $c_0$, $s$ and $d$.
> - $N$ — the number of parameters of a network, used for the shallow comparison.
> - $\mathrm{dist}$ — the distance in the uniform norm between the truncated target class and the truncated network class: the supremum over the targets of the infimum over the networks of the uniform error.
> - $\Phi_{L,s}^{pool}$ — the source's class of deep convolutional networks with zero padding, max pooling, filter size $s$ and depth $L$; the source writes it with the script capital phi.
> - $s$ — the filter size of the convolutional layers, an integer with $s \ge 2$.
> - $M$ — the truncation level of the target class and of the network class; the source also uses the letter for the bound on the labels in its learning theorem.
> - $\mu$ — the Hölder exponent of the derivatives of order $s$ of the source's smooth class.

## Proof

In the source, Section 4. The upper bound builds on the approximation rate of deep fully connected networks with fixed width $2d+10$ (the source's Lemma 4.1, from its reference [18]) and on the encoding of translation equivariance by the convolution structure; the lower bound is the classical lower bound for the smooth class, which the network class cannot beat.

## Remarks

- The two bounds differ by one power of $\log L$: the rate is optimal "up to a logarithmic factor" in the source's words, and the gap is not settled.
- The network's width stays bounded and its number of free parameters grows linearly in the depth, $O(L)$; the rate is read in the depth, and the paper's point is that depth alone, with no fully connected layers, gives the rate of deep fully connected networks of width $2d+10$.
- The target class is the source's $(r, c_0)$-smooth class on the cube: $r$-times differentiable with the derivatives of order $r$ Hölder continuous of exponent $\mu \le 1$. This wiki states the smoothness through [[Target in a Holder ball on the unit cube]]; the two classes agree up to the radius, which the theorem absorbs into the constants.
- The truncation at level $M$ is part of the statement: both the target class and the network class are clipped at level $M$, because the approximation is measured on bounded functions.
- The theorem says nothing about training: it is an existence statement about the best network of the class, and the learning counterpart is [[Empirical risk minimization over a zero-padded convolutional network with max pooling reaches the minimax rate of a Holder class up to log factors]].