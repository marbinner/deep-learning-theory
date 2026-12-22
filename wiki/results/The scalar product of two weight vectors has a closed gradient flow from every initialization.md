---
type: result
summary: "If a loss depends on two weight vectors through their scalar product only, gradient flow moves the product at a speed that is a function of the product and of one number fixed at initialization."
rigor: proved
kind: proposition
provenance: published
source: "[[marcotte2026intrinsic]]"
locator: "Proposition 3.10; proof in Appendix J"
assumes: ["[[Deep linear network (definition)]]", "[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]", "[[Gradient flow (definition)]]"]
uses: ["[[Intrinsic dynamic property]]"]
shows: ["[[Intrinsic dynamic property]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Let $u, v \in \mathbb{R}^m$ be trained by [[gradient flow (definition)|gradient flow]] on $\mathcal{J}(z)$ with $z = u^\top v$. This is a [[deep linear network (definition)|linear network]] with $L = 2$ and one input and one output, and its [[Loss of a linear network that is a differentiable function of its end-to-end matrix|loss is a function of its end-to-end map]] $z$. Set

$$D = u_0 u_0^\top - v_0 v_0^\top , \qquad \omega^2 = 2 \operatorname{tr}(D^2) - (\operatorname{tr} D)^2 \ge 0 .$$

Then from every initialization

$$\frac{\mathrm{d}z}{\mathrm{d}t} = - \sqrt{\omega^2 + 4 z^2} \; \mathcal{J}'(z) ,$$

and $\omega$ does not change during training. So every initialization has the [[intrinsic dynamic property]] with respect to $z$, whatever the width $m$.

```quote
Let $\theta\coloneqq(u,v)$ with $u\in\mathbb{R}^{r}$ and $v\in\mathbb{R}^{r}$. Then $z\coloneqq\phi_{\mathtt{Lin}}(\theta)=\langle u,v\rangle\in\mathbb{R}$. We denote $S\coloneqq u_{t=0}u_{t=0}^{\top}-v_{t=0}v_{t=0}^{\top}\in\mathbb{R}^{r\times r}$. Then one has $\dot{z}=-\sqrt{2\mathrm{tr}(S^{2})-\mathrm{tr}(S)^{2}+4z^{2}}\nabla f(z).$
```

```figure
id: closed-speed-of-a-scalar-product
title: Speed of the product *z* of two linear layers for a loss gradient of one, against *z*
about: The factor of the proposition that turns the derivative of the loss into the velocity of the product z = u·v, the square root of ω² + 4z², for z from −2 to 2. The number ω is fixed by the initialization. The grey curve is the balanced start, ω = 0, for which the speed vanishes at z = 0.
x: product *z* | -2 .. 2
y: speed for a loss derivative of one | 0 .. 6
control: w | *ω*, fixed at the start | 0 .. 4 step 0.1 | 2
series: the start with this *ω* | sqrt(w^2 + 4*x^2)
series: balanced start, *ω* = 0 | 2*abs(x) | grey
```

> [!notation]
> - $u$ — the weights from the input to the $m$ hidden units.
> - $v$ — the weights from the $m$ hidden units to the output.
> - $z$ — the scalar product $u^\top v$, which is the map that the network computes.
> - $D$ — the difference of the outer products of the two weight vectors at initialization.
> - $\omega$ — a non-negative number that the initialization fixes.

## Proof

Appendix J of the source. We give the calculation. The flow is $\dot u = -\mathcal{J}'(z) v$ and $\dot v = -\mathcal{J}'(z) u$, so $\dot z = -(\lVert u \rVert^2 + \lVert v \rVert^2)\, \mathcal{J}'(z)$ and

$$\frac{\mathrm{d}}{\mathrm{d}t} \bigl( \lVert u \rVert^2 + \lVert v \rVert^2 \bigr) = -4 z \, \mathcal{J}'(z) .$$

Hence $( \lVert u \rVert^2 + \lVert v \rVert^2 )^2 - 4 z^2$ is constant. Expanding the two traces at $t = 0$ shows that this constant is $\omega^2$.

## Remarks

- It is the one case of a two-layer linear network in which closure on the end-to-end map does not depend on the start. With more than one input or output a random start of a wide network almost never has it: [[A random start of two wide linear layers almost surely does not close on their product]].
- The statement holds for as long as the flow exists.
