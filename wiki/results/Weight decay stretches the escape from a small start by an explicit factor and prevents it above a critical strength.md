---
type: result
summary: "Where small weights leave the origin after a time that is a power of the inverse of their size, weight decay below a critical strength lengthens this time by an explicit factor. Above that strength the weights never leave."
rigor: proved
kind: theorem
provenance: original
author: "Unpublished manuscript \"Seven laws of learning dynamics\"; proofs written out by Claude Opus 5.6"
date: "2026-12-25"
experiment: escape-with-weight-decay
assumes: ["[[Homogeneous leading term of order above two at the origin]]", "[[Initialization at a vanishing scale]]", "[[Gradient flow (definition)]]"]
uses: ["[[Weight decay (definition)]]"]
about: ["[[Weight decay]]", "[[Saddle-to-saddle dynamics]]", "[[Initialization schemes]]"]
independent-of: [data, target, architecture, regime]
review: draft
---

**Setting.** The loss has a [[Homogeneous leading term of order above two at the origin|leading term $Q$ of order $L>2$ at the origin]]. That is, $\mathcal{L}=\mathcal{L}(0)-Q+E$ with $\lVert\nabla E(\theta)\rVert\le C\lVert\theta\rVert^{L-1+\delta}$ for $\lVert\theta\rVert\le\varrho$. (For a network without biases and with small weights, $L$ is usually the depth.) The parameters start at $\theta_0=\varepsilon u$ for a fixed vector $u\ne0$ and a [[Initialization at a vanishing scale|scale $\varepsilon$ that tends to zero]], and follow [[Gradient flow (definition)|gradient flow]] with [[Weight decay (definition)|weight decay]],

$$\dot\theta_t=-\nabla\mathcal{L}(\theta_t)-\lambda\theta_t .$$

Let $v$ solve the leading flow $\dot v=\nabla Q(v)$ from $v_0=u$. We ask that it blows up at a finite time $\tau$. This is so, for example, whenever $Q(u)>0$. For a small fixed radius $\varrho_1>0$ let $T_\lambda$ be the first time at which $\lVert\theta_t\rVert=\varrho_1$, the time of the escape, and $T_\lambda=\infty$ if there is none.

**Theorem.** There is a radius $\varrho_\star>0$ that depends on the loss and on $u$ only, such that for every $\varrho_1\in(0,\varrho_\star]$, as $\varepsilon\to0$:

1. Without weight decay, $T_0=(\tau+o(1))\,\varepsilon^{-(L-2)}$.
2. Let $\lambda=\xi\,\lambda_{\mathrm{c}}$ with a fixed $\xi\in(0,1)$ and

$$\lambda_{\mathrm{c}}=\frac{\varepsilon^{L-2}}{(L-2)\,\tau}=\frac{1+o(1)}{(L-2)\,T_0}.$$

Then

$$\frac{T_\lambda}{T_0}\longrightarrow\frac{-\log(1-\xi)}{\xi} .$$

3. Let $\lambda=\xi\,\lambda_{\mathrm{c}}$ with a fixed $\xi>1$. Then for all small $\varepsilon$ the parameters never escape, and $\theta_t\to0$.

```figure
id: escape-with-weight-decay
title: How much longer small weights stay near the origin with weight decay
about: The limits of the theorem: the time to leave the origin with weight decay over the time without, against the weight decay as a share ξ of its critical value, for ξ from 0 to 1. The curve for order above two is −log(1 − ξ)/ξ. The grey curve is 1/(1 − ξ), the factor for a loss whose leading term has the order two, where the critical value is the largest growth rate.
x: weight decay as a share of its critical value | 0.001 .. 0.999
y: escape time over that without weight decay | 0 .. 8
series: order above two | -ln(1 - x) / x
series: order two | 1 / (1 - x) | grey
```

> [!notation]
> - $Q$ — the leading term of the fall of the loss near the origin.
> - $\varepsilon$ — the scale of the start, and $u$ its direction and shape.
> - $v$ — the solution of the leading flow from $u$.
> - $\tau$ — the time at which it blows up.
> - $E$ — the rest of the loss.
> - $C$, $\delta$, $\varrho$ — the positive constants that bound its gradient near the origin.
> - $\varrho_1$ — the radius that counts as escaped, and $\varrho_\star$ a radius up to which the theorem holds.
> - $T_\lambda$ — the time of the escape with the weight decay $\lambda$.
> - $\lambda_{\mathrm{c}}$ — the critical weight decay.
> - $\xi$ — the weight decay as a share of the critical one.

## Proof

**Rescaling.** Write $\theta_t=\varepsilon\psi(s)$ with $s=\varepsilon^{L-2}t$, and $\Lambda=\lambda\varepsilon^{-(L-2)}=\frac{\xi}{(L-2)\tau}$. The gradient of $Q$ is homogeneous of order $L-1$, so

$$\psi'=\nabla Q(\psi)-\Lambda\psi+e(\psi),\qquad\lVert e(\psi)\rVert\le C(\varepsilon\lVert\psi\rVert)^\delta\,\lVert\psi\rVert^{L-1}\quad\text{for }\varepsilon\lVert\psi\rVert\le\varrho,\tag{1}$$

with $\psi(0)=u$. The escape is the time at which $\lVert\psi\rVert=\varrho_1/\varepsilon$.

**The flow without the rest.** Let $A(s)=\frac{1-\mathrm{e}^{-(L-2)\Lambda s}}{(L-2)\Lambda}$, and $A(s)=s$ if $\Lambda=0$. Then

$$\bar\psi(s)=\mathrm{e}^{-\Lambda s}\,v(A(s))\tag{2}$$

solves (1) with $e=0$. Indeed its derivative is $-\Lambda\bar\psi+\mathrm{e}^{-\Lambda s}\mathrm{e}^{-(L-2)\Lambda s}\nabla Q(v)$, and $\nabla Q(\bar\psi)=\mathrm{e}^{-(L-1)\Lambda s}\nabla Q(v)$. It blows up when $A(s)=\tau$. For $\xi<1$ this is the time

$$s_\star=\frac{-\log(1-(L-2)\Lambda\tau)}{(L-2)\Lambda}=\tau\,\frac{-\log(1-\xi)}{\xi},$$

and $s_\star=\tau$ if $\Lambda=0$. For $\xi>1$ we have $A(s)<\tau/\xi<\tau$ for all $s$, so $v(A(s))$ stays bounded and $\bar\psi(s)\to0$.

**No earlier escape.** On an interval $[0,s_1]$ with $s_1<s_\star$, $\bar\psi$ is bounded, and the error $e$ tends to zero uniformly on bounded sets as $\varepsilon\to0$. The right side of (1) is locally Lipschitz up to this error. So $\psi\to\bar\psi$ uniformly on $[0,s_1]$. For small $\varepsilon$ the radius $\varrho_1/\varepsilon$ is not reached before $s_1$.

**No later escape.** Let $\xi<1$, or $\Lambda=0$. For $\psi\ne0$ let $N(\psi)=Q(\psi)/\lVert\psi\rVert^L$, which does not change if $\psi$ is rescaled. Its gradient is

$$\nabla N(\psi)=\lVert\psi\rVert^{-L}\Bigl(\nabla Q(\psi)-\frac{\langle\nabla Q(\psi),\psi\rangle}{\lVert\psi\rVert^2}\,\psi\Bigr),\qquad\langle\nabla Q(\psi),\psi\rangle=L\,Q(\psi),\tag{3}$$

which is orthogonal to $\psi$ and has a nonnegative inner product with $\nabla Q(\psi)$. So $N$ does not fall along $v$. If $N(v)\le0$ up to the time $\tau$, then $\frac{\mathrm{d}}{\mathrm{d}s}\lVert v\rVert^2=2LQ(v)\le0$, and $v$ would not blow up. So there is a number $\nu>0$, which depends on $Q$ and $u$ only, with $N(v)\ge2\nu$ from some time before $\tau$ on. (If $Q(u)>0$, then $N(v)\ge N(u)>0$ at all times, and $\frac{\mathrm{d}}{\mathrm{d}s}\lVert v\rVert\ge LN(u)\lVert v\rVert^{L-1}$ shows the blow-up.) By (2) the same holds for $\bar\psi$ near $s_\star$, and $\lVert\bar\psi\rVert\to\infty$ there.

Let $M>0$ be large. There is a time $s_1<s_\star$ with $\lVert\bar\psi(s_1)\rVert>M$ and $N(\bar\psi(s_1))\ge2\nu$. For small $\varepsilon$ then $\lVert\psi(s_1)\rVert\ge M$ and $N(\psi(s_1))\ge\frac32\nu$. From $s_1$ until the escape, as long as $N(\psi)\ge\nu$, the norm $\varsigma=\lVert\psi\rVert$ satisfies

$$\varsigma'\ge\varsigma^{L-1}\bigl(L\nu-\Lambda\varsigma^{-(L-2)}-C\varrho_1^\delta\bigr)\ge\tfrac12L\nu\,\varsigma^{L-1},\tag{4}$$

if $\Lambda M^{-(L-2)}\le\frac14L\nu$ and $C\varrho_1^\delta\le\frac14L\nu$. The first holds for large $M$, the second for small $\varrho_1$. Let $\Gamma$ be the maximum of $\lVert\nabla Q\rVert$ on the unit sphere. By (3) and (1), $\frac{\mathrm{d}}{\mathrm{d}s}N(\psi)\ge\langle\nabla N(\psi),e(\psi)\rangle\ge-\Gamma C(\varepsilon\varsigma)^\delta\varsigma^{L-2}$. We divide by (4) and integrate over $\varsigma$ up to $\varrho_1/\varepsilon$: $N$ falls by at most

$$\int_0^{\varrho_1/\varepsilon}\frac{2\Gamma C}{L\nu}\,\varepsilon^\delta\varsigma^{\delta-1}\,\mathrm{d}\varsigma=\frac{2\Gamma C}{L\nu\delta}\,\varrho_1^\delta ,$$

which is less than $\frac12\nu$ if $\varrho_1$ is small. Let $\varrho_\star\le\varrho$ be a radius such that this and $C\varrho_1^\delta\le\frac14L\nu$ hold for all $\varrho_1\le\varrho_\star$. These conditions contain only $C$, $\delta$, $\varrho$, $L$, $\Gamma$ and $\nu$, so $\varrho_\star$ depends on the loss and on $u$, and not on $\xi$, $M$ or $\varepsilon$. After $\varrho_1$ we choose $M$, then $s_1$, and $\varepsilon$ last. So $N\ge\nu$ holds until the escape, and with it (4). By (4) the time from $s_1$ to the escape is at most $\int_M^\infty\frac{2\,\mathrm{d}\varsigma}{L\nu\varsigma^{L-1}}=\frac{2}{L(L-2)\nu}M^{-(L-2)}$. The escape therefore happens before $s_\star+\frac{2}{L(L-2)\nu}M^{-(L-2)}$, for every large $M$ and all $\varepsilon$ below a bound that depends on $M$. With the step before, the time of the escape in the variable $s$ tends to $s_\star$. This is part 1 for $\Lambda=0$, and part 2 for $\xi<1$.

**Above the critical strength.** Let $\xi>1$. For $\varsigma=\lVert\psi\rVert$, (1) gives $\varsigma'\le\varsigma\,(-\Lambda+(\Gamma+C\varrho^\delta)\varsigma^{L-2})$ as long as $\varepsilon\varsigma\le\varrho$. This is at most $-\frac12\Lambda\varsigma$ where $\varsigma\le\mu$, for a small $\mu>0$. Choose $s_1$ with $\lVert\bar\psi(s_1)\rVert<\frac12\mu$. For small $\varepsilon$, $\psi$ is close to $\bar\psi$ up to $s_1$, so it stays bounded there and has a norm below $\mu$ at $s_1$. From then on it falls to zero. $\blacksquare$

> [!notation]
> - $\psi$ — the parameters in units of $\varepsilon$, as a function of the rescaled time $s$. A prime is the derivative in $s$.
> - $\Lambda$ — the weight decay in the rescaled time.
> - $e$ — the rest of the gradient in these units.
> - $A$ — how long the leading flow runs without weight decay to do what it does in the time $s$ with it.
> - $\bar\psi$ — the solution without the rest. $s_\star$ is the time at which it blows up.
> - $s_1$ — a time before $s_\star$.
> - $N$ — the leading term over the power $L$ of the norm.
> - $\nu$ — half a lower bound of $N$ near the blow-up.
> - $M$ — a large number.
> - $\Gamma$ — the largest norm of $\nabla Q$ on the unit sphere.
> - $\varsigma$ — the norm of $\psi$.
> - $\mu$ — a small norm.

## Remarks

- **Why there is a critical strength.** Weight decay shrinks the weights like $\mathrm{e}^{-\lambda t}$, and a pull of order $L-1$ in the weights then fades like $\mathrm{e}^{-(L-2)\lambda t}$ relative to them. A pull that fades at this rate does in all time only as much as the full pull does in the time $1/((L-2)\lambda)$. If the escape needs longer than that, it never happens.
- **A rule to read off.** A network that needs the time $T_0$ to leave its first plateau without weight decay never leaves it once $\lambda>1/((L-2)T_0)$. In steps of the size $\eta$, the product $\eta\lambda$ times the number of steps that the plateau lasts without weight decay has to stay below $1/(L-2)$. (With weight decay the plateau is longer, and the same product at its end is $-\log(1-\xi)/(L-2)$, which can be larger.) This holds in the limit of a small start and for the plateau at the origin. Exactly at the critical strength the rest $E$ of the loss decides.
- **Order two.** If the leading term is a quadratic form whose largest growth rate is $\mu_1$, and $u$ has a component along a direction that grows at this rate, small weights grow like $\mathrm{e}^{(\mu_1-\lambda)t}$. The time is $\frac{1+o(1)}{\mu_1-\lambda}\log\frac1\varepsilon$, which gives the factor $1/(1-\xi)$ with $\xi=\lambda/\mu_1$. The critical strength then does not depend on the size of the start, whereas for $L>2$ it falls like $\varepsilon^{L-2}$.
- **Activations with a kink.** The loss of a network of ReLU units without biases has a homogeneous leading term, but its gradient need not be continuous on a finite sample, and the theorem does not cover it.
- **Where it comes from.** The theorem is part of Law 6 of *Seven laws of learning dynamics*, an unpublished manuscript that was given to this wiki on 25 December 2026. The change of time (2) is the idea of the proof there. The manuscript also has the statement for the full loss, with the same condition on the rest and the same use of the ratio $N$, and it comes with proofs in Lean 4, which were not compiled here. The proof above was written for this page.
- **What was known.** For the leading flow of a two-layer network on modular addition, where $L=3$, [[wang2026probability]] have the change of time, the factor and the threshold (Proposition 2 and Appendix E.4). The change of time holds for every homogeneous equation with a linear term, by Proposition 2.3 of [[lototsky2007random]], who also notes that enough damping removes the blow-up. That small weights escape after a time of the order $\varepsilon^{-(L-2)}$ without weight decay is in [[jacot2022saddle]] (Section 5.1) for deep linear networks, where the ratio $N$ controls the rest of the loss as it does here, in [[kumar2025understanding]] (Theorem 10) for homogeneous networks, and [[The time of the first escape of a deep smooth network is set by the number of layers that start small|for deep smooth networks]] in terms of the layers that start small. [[ziyin2022exact]] show that weight decay makes the origin of a deep linear network a local minimum (Proposition 2). New in the manuscript, as far as we could find, is the statement for the true loss, with the terms beyond the leading one, at every order above two, and with the return to the origin above the threshold.
