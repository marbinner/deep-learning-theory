---
type: result
summary: Near the first predicted growth time, the number of Gaussian starts has a geometric limit. Conditional on their count, the directions are independent uniform draws from the four vertices and their opposites.
rigor: proved
kind: theorem
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Two-layer network with an output scale]]", "[[Independent standard Gaussian entries of the weight matrices]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Width to infinity with the sample size fixed]]"]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]"]
models: ["[[Two-layer network]]"]
review: draft
---

How often does a second early neuron give a different direction? The [[Matching growth times fills eight directions under gradient flow on tetrahedral inputs|matched growth time experiment]] distinguishes the four vertices and their opposites. For an Gaussian start, the number of neurons in a short time window is random. Two of them can point the same way.

Take the [[Growth time of a neuron on tetrahedral inputs|growth times]] for the leading equation on the [[Tetrahedral inputs with unit labels|four tetrahedral inputs]]. Draw $m$ independent standard Gaussian four-vectors $\xi_j$, one per neuron, with the output weight first. If the product of signs is negative, reverse the sign of the entry with smallest absolute value. For either product, obtain the predicted direction by dividing the last three signs by $\sqrt{3}$. These are directions of the input weights in the leading equation as each neuron approaches its own growth time.

Let $T_{(1)}$ be the earliest time. For $s\geq 0$ count all neurons, including the first, with

$$T(\xi_j)\leq T_{(1)}+\frac{s}{c(\log m)^2},\qquad c=2/\sqrt{3}.$$

Write $N_m(s)$ for their number and $C_m(s)$ for the number of distinct predicted directions among them. For every fixed integer $k\geq 1$, as $m\to\infty$,

$$\mathbb{P}(N_m(s)>k)\to (1-\exp(-s))^k.$$

Conditional on all growth times, the predicted directions are independent and uniform on the eight possibilities at **every** width. Consequently,

$$\mathbb{P}(C_m(s)\geq 2)\to\frac{7(1-\exp(-s))}{7+\exp(-s)},\qquad
\mathbb{E}[C_m(s)]\to\frac{8}{1+7\exp(-s)}.$$

At $s=\log 2$, the limiting probability of at least two neurons is $1/2$. The probability of at least two distinct directions tends to $7/15$.

> [!notation]
> - $T_{(j)}$ — the $j$-th smallest predicted growth time.
> - $s$ — length of the window in units of $1/(c(\log m)^2)$.
> - $N_m(s)$ — number of neurons in this window.
> - $C_m(s)$ — number of distinct predicted directions among them.

```figure
id: tetrahedron-nearby-directions
title: How often do the early neurons point in different directions?
about: The curves show limiting probabilities for Gaussian starts. The space between the first two curves represents windows with several neurons but only one predicted direction. At log 2 the three probabilities are one half, seven fifteenths and one quarter.
x: scaled window length | 0 .. 4
y: limiting probability | 0 .. 1
series: at least two neurons | 1-exp(-x)
series: at least two directions | 7*(1-exp(-x))/(7+exp(-x))
series: at least three neurons | (1-exp(-x))^2
rule: x = 0.69314718056 | log 2
```

## Proof

**Predicted directions are independent of growth times.** The three coordinates other than the initially smallest in absolute value keep their signs. The signed smallest coordinate in the growth-time integral eventually becomes positive, so the final sign product is positive. Differences of squares are constant. Hence all four magnitudes have ratios tending to one, giving the stated direction after normalizing the last three coordinates.

Condition on all initial magnitudes and on each neuron's sign product. This fixes all the times by the integral formula. For one neuron, each of the eight sign patterns with the given product is equally likely. The potential sign flip maps those patterns bijectively to the eight patterns with positive product. Each choice of the final three signs occurs exactly once. The conditional law is the same for all magnitudes and products, and the draws are independent across neurons. This proves the assertion even after ordering by time.

**Separate the radius from the direction.** For one start $\xi$, put $A=\lVert\xi\rVert^2/2$ and $V=\xi/\lVert\xi\rVert$. The Gaussian density in polar coordinates factors into uniform direction on $\mathbb{S}^3$ and radial density proportional to $r^3\exp(-r^2/2)$. Thus $A$ is independent of $V$ and has density $a\exp(-a)$ for $a>0$. By the scaling of the growth time,

$$Z=\frac{1}{cT(\xi)}=\frac{A}{D},\qquad D=\frac{cT(V)}{2}.$$

All coordinates are nonzero and the smallest absolute coordinate is unique almost surely, so the integral defining the growth time is finite.

**Why the lower bound of one is sharp.** In the leading equation, write $Q=\sum_{j=1}^4 q_j^2$ for the squared norm of a trajectory starting on the unit sphere. The arithmetic-geometric mean inequality gives

$$\frac{\mathrm{d}Q}{\mathrm{d}\tau}=8c\prod_{j=1}^4 q_j\leq 8c(Q/4)^2=\frac{c}{2}Q^2.$$

Integrating the inequality for $1/Q$ from $Q(0)=1$ to divergence gives $T(V)\geq 2/c$. Conversely, approach the direction $(1,1,1,1)/2$ through positive directions with a unique smallest coordinate. In the defining integral the lower endpoint tends to $1/2$ and the integrand tends to $u^{-3}$. Near this direction it is bounded by $u^{-3}$ on $u\geq 1/4$ when extended by zero below its lower endpoint. The integral therefore tends to $2$ before division by $c$. Every such neighborhood has positive probability. Hence $D\geq1$ and $\mathbb{P}(D<1+\delta)>0$ for every $\delta>0$.

**The upper tail of the reciprocal time.** Integrating the density of $A$ gives

$$G(\beta)=\mathbb{P}(Z>\beta)=\mathbb{E}[(1+\beta D)\exp(-\beta D)],\qquad \beta>0.$$

Since $(1+a)\exp(-a)$ decreases for $a>0$,

$$\mathbb{P}(D<1+\delta)\exp(-(1+\delta)\beta)\leq G(\beta)\leq(1+\beta)\exp(-\beta).$$

Letting $\beta\to\infty$ and then $\delta\to0$ gives $\log G(\beta)/\beta\to-1$. Also, conditional on $Z>\beta$, the probability that $D\geq 1+\delta$ tends to zero. Its numerator is at most $(1+\beta(1+\delta))\exp(-(1+\delta)\beta)$ and its denominator satisfies the lower bound with $\delta/2$. Consequently, for fixed $s\geq 0$,

$$\frac{G(\beta+s)}{G(\beta)}
=\mathbb{E}\!\left[\left(1+\frac{sD}{1+\beta D}\right)\exp(-sD)\,\middle|\,Z>\beta\right]
\to \exp(-s).$$

Indeed $sD/(1+\beta D)\leq s/\beta$, and the exponential is bounded and converges in conditional probability to $\exp(-s)$.

**From tail ratios to gaps.** Write $Z_{[j]}=1/(cT_{(j)})$ for the $j$-th largest reciprocal time. For $0<\delta<1$ the expected number above $(1+\delta)\log m$ tends to zero, while the expected number above $(1-\delta)\log m$ tends to infinity, by the logarithmic tail estimate. These counts are binomial with variance at most their mean. Markov's inequality for the first count and Chebyshev's inequality for the second give $Z_{[j]}/\log m\to1$ in probability for every fixed $j$.

Conditional on $Z_{[k+1]}=\beta$, the $k$ larger values, in random order, are independent draws conditional on exceeding $\beta$. This follows by factoring the joint density of the independent observations according to which lie above and below $\beta$. The density exists because $Z$ is a mixture of scaled copies of $A$. Thus

$$\mathbb{P}(Z_{[1]}-Z_{[k+1]}\leq s \mid Z_{[k+1]}=\beta)
=\left(1-\frac{G(\beta+s)}{G(\beta)}\right)^k.$$

As $Z_{[k+1]}$ tends to infinity in probability, averaging this bounded expression gives the limit $(1-\exp(-s))^k$. Finally,

$$c(\log m)^2(T_{(k+1)}-T_{(1)})=
(Z_{[1]}-Z_{[k+1]})\frac{(\log m)^2}{Z_{[1]}Z_{[k+1]}}.$$

The last factor tends to one in probability, so the continuous limiting distribution is unchanged. The event that the left side is at most $s$ is exactly $N_m(s)>k$.

**Counting directions.** Given $N_m(s)=k$, all directions agree with the first with probability $8^{1-k}$, and a particular direction is absent with probability $(7/8)^k$. The conditional expected count of distinct directions is therefore $8(1-(7/8)^k)$. The limiting mass at $k$ is $\exp(-s)(1-\exp(-s))^{k-1}$. Average the two bounded expressions against these masses and sum the geometric series to get the two direction formulas. Passing to the limit is justified by truncating at any fixed count and then letting the cutoff increase, since the limiting tail tends to zero.

> [!notation]
> - $r$ — radial coordinate of the Gaussian start.
> - $A$ — half the squared radius of the Gaussian start.
> - $a$ — a possible value of $A$.
> - $V$ — the direction of the start.
> - $D$ — the growth time of the direction divided by $2/c$.
> - $Z$ — the reciprocal of $cT(\xi)$, with $Z_{[j]}$ the $j$-th largest of these scores.
> - $Q$ — the squared norm along the leading equation from a unit start.
> - $\delta$ — a positive tolerance.
> - $G$ — the survival function of $Z$.
> - $\beta$ — a positive threshold for $Z$.

## Remarks

The window is defined by the predicted times at initialization. Reaching a direction in the leading equation and contributing appreciably to the trained network at a common observation time are different events. In particular, two neurons with opposite input directions count separately here.
