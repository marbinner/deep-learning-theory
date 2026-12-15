---
type: result
aliases: ["A convolutional network with one-side zero padding and a weight constraint approximates a Holder target at the rate of depth to the minus smoothness over the dimension"]
summary: A convolutional network with one-side zero padding and a weight constraint approximates a Hölder target on the unit cube at rate depth to the minus smoothness over the dimension, for smoothness below half the dimension plus three halves.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2024rates]]"
locator: "Theorem 1"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[The weights of a zero-padded convolutional network satisfy a product bound]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $0 < \alpha < (d+3)/2$ be the smoothness index and $s \in [2:d]$ the filter size. If the depth satisfies $L \ge \lceil (d-1)/(s-1) \rceil$ and the weight bound satisfies $M \gtrsim L^{(3d+3-2\alpha)/(2d)}$, then the uniform error of the best network of the constrained class on the unit ball of the Hölder space is at most

$$\sup_{h \in \mathcal{H}^\alpha(1)} \inf_{f \in \mathcal{CNN}(s,6,L,M)} \lVert h - f \rVert_{L^\infty([0,1]^d)} \lesssim L^{-\alpha/d}.$$

The class $\mathcal{CNN}(s,6,L,M)$ has $J = 6$ channels, one-side zero padding, fixed width $d$ in positions and no residual blocks; the weight constraint is [[The weights of a zero-padded convolutional network satisfy a product bound]]. Here $h$ is a target of the unit ball and $f$ a network of the class.

```quote
Let $0<\alpha<(d+3)/2$ and $s\in[2:d]$. If $L\geq\lceil\frac{d-1}{s-1}\rceil$ and $M\gtrsim L^{\frac{3d+3-2\alpha}{2d}}$, then

$$\sup_{h\in\mathcal{H}^{\alpha}(1)}\inf_{f\in\mathcal{CNN}(s,6,L,M)}\|h-f\|_{L^{\infty}([0,1]^{d})}\lesssim L^{-\frac{\alpha}{d}}.$$

The approximation rate $\mathcal{O}(L^{-\alpha/d})$ is slightly better than $\mathcal{O}((L/\log L)^{-\alpha/d})$ in [24, Corollary 4] and [19, Theorem 1] for ResNet-type CNNs.
```

> [!notation]
> - $s$ — the filter size of the convolutional layers, an integer with $2 \le s \le d$.
> - $h$ — a target of the unit ball of the Hölder space, the function the network approximates.

## Proof

In the source, Section 2.1. The proof builds a shallow ReLU network's worth of units into the convolutional architecture with explicit weight bounds: Lemma 2 implements one shallow unit — a rectified linear unit of an affine function of the input, with output coefficient, input direction and bias — by a convolutional network of depth $\lceil (d-1)/(s-1) \rceil$ and three channels with an explicit weight bound, and Lemma 3 assembles a shallow network of $N$ units into a convolutional network of six channels and depth $NL_0$ with an explicit weight bound; the approximation bound of the shallow class, from the source's reference [37], then gives the rate.

## Remarks

- The rate $L^{-\alpha/d}$ is the same as the rate of the source's reference [37] for a slightly different architecture, and the source notes it is slightly better than the rate $(L/\log L)^{-\alpha/d}$ of residual-network results; unlike those, it needs no residual blocks and no downsampling.
- The smoothness restriction $\alpha < (d+3)/2$ comes from the shallow-network approximation bound the proof uses, not from the architecture: the source says the case above it is open and suggests deriving a bound for high smoothness first (Remark 4 and Section 5).
- The weight constraint is what makes the rate slow: under a weight constraint one can only get the slow rate $O(L^{-\alpha/d})$, while unconstrained networks reach super-convergence rates by bit extraction (Section 2.1).
- The theorem is an existence statement about the best network of the constrained class; the learning counterpart with the same class is [[Least squares over a zero-padded convolutional network attains the minimax rate of a Holder ball]].
- The network has fixed width $d$ in positions and $J$ channels, so its number of parameters grows linearly in the depth; the approximation is uniform on the whole cube. The source writes the unit ball of the Hölder space with the script capital H and the superscript $\alpha$; this wiki reserves the script H for the reproducing kernel Hilbert space, so the ball is named in prose.