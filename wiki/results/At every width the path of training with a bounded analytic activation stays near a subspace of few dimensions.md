---
type: result
summary: "If the path of training extends to a bounded holomorphic function of complex time, it is close to a subspace with about half the hyperbolic length of the time as its dimension for each digit, at every width. As many saved points rebuild it."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: dimension-of-a-training-path
assumes: ["[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Bounded activation that is holomorphic in a strip]]"]
uses: ["[[Predictive summary of training]]"]
proof-uses: ["[[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Effective dimension of the training trajectory]]", "[[Closure of training on a small state]]"]
review: draft
---

During training the weights $\theta_t\in\mathbb{R}^p$, $0\le t\le T$, run along a path. Its **dimension at the accuracy $\varepsilon$** is the least dimension of an affine subspace of $\mathbb{R}^p$ from which no point of the path is farther away than $\varepsilon$. Distances are measured in any norm on $\mathbb{R}^p$. We use the same sign for a norm on $\mathbb{C}^p$ that agrees with it and satisfies $\lVert\zeta u\rVert=\lvert\zeta\rvert\,\lVert u\rVert$ for complex numbers $\zeta$.

If the activation is analytic and bounded near the real line, the path extends to complex times near $[0,T]$. The theorem bounds its dimension by a number that is computed from the region of complex times in which it stays bounded. The number of weights does not appear in it.

**1. A path that extends to complex times has few dimensions.** Let $U$ be an open and simply connected part of the complex plane, not the whole plane, that contains $[0,T]$ and is symmetric about the real axis. Let the path extend to a holomorphic function on $U$ with $\lVert\theta_z-\theta_\star\rVert\le M$ for some $\theta_\star\in\mathbb{R}^p$. Let $\Lambda$ be the length of $[0,T]$ in the hyperbolic metric of $U$. This means the following. Map $U$ one to one and holomorphically onto the right half plane, such that real times go to positive numbers. Then $\Lambda$ is the logarithm of the ratio of the images of $T$ and $0$. For a strip of half width $\varrho$ around the real axis it is $\frac{\pi T}{2\varrho}$. Then for $\varepsilon<2M$ the dimension at the accuracy $\varepsilon$ is at most

$$\Bigl\lceil\frac2{\pi^2}\,(\Lambda+\log4)\,\log\frac{2M}\varepsilon\Bigr\rceil .\tag{1}$$

A few saved points are enough to rebuild the path. For every $q\ge1$ there are times $t_1,\ldots,t_q\in[0,T]$ and real functions $\alpha_1,\ldots,\alpha_q$ of time that depend on $U$, $T$ and $q$ only, with

$$\Bigl\lVert\theta_t-\theta_\star-\sum_{j=1}^q\alpha_j(t)\,(\theta_{t_j}-\theta_\star)\Bigr\rVert\le2M\exp\Bigl(-\frac{\pi^2q}{2(\Lambda+\log4)}\Bigr),\qquad0\le t\le T.\tag{2}$$

The same times and the same functions of time work for every other number that extends to a bounded holomorphic function on $U$, with the bound on this number in place of $M$ and zero in place of $\theta_\star$. In part 4 this number is the loss.

**2. The bound counts radii of convergence.** Let the path extend to the disc of radius $\varrho_t$ around each $t\in[0,T]$, where $\varrho_t>0$ is continuous in $t$, and let $\lVert\theta_z-\theta_\star\rVert\le M$ on all these discs. Then part 1 holds with

$$\Lambda\le2\int_{[0,T]}\frac{\mathrm{d}t}{\varrho_t} .\tag{3}$$

If the radius is the same number $\varrho$ at all times, then $\frac2{\pi^2}(\Lambda+\log4)$ can be replaced by $\frac T{\pi\varrho}+0.38$ in (1), and the exponent in (2) by $-q\,\bigl(\frac T{\pi\varrho}+0.38\bigr)^{-1}$.

This applies to every training rule $\dot\theta_t=v(\theta_t)$ for which $v$ extends to a holomorphic map with $\lVert v\rVert\le G$ on the set of the points of $\mathbb{C}^p$ whose distance from the path is less than $\delta$. Then $\varrho=\delta/G$, $\theta_\star=\theta_{T/2}$ and $M=\delta+\frac12GT$ are allowed, and for $\varepsilon<GT+2\delta$ the dimension at the accuracy $\varepsilon$ is at most

$$\Bigl\lceil\Bigl(\frac T{\pi\varrho}+0.38\Bigr)\log\frac{GT+2\delta}\varepsilon\Bigr\rceil .\tag{4}$$

**3. Networks of every width.** Let the loss be $\mathcal{L}(\theta)=\frac1{2n}\sum_{i=1}^n(f(x_i;\theta)-y_i)^2$ and $e_0=\sqrt{2\mathcal{L}(\theta_0)}$, the root of the mean square error at the start. Let the activation be [[Bounded activation that is holomorphic in a strip|bounded and holomorphic in a strip]]: $\lvert\varphi\rvert\le c_0$ and $\lvert\varphi'\rvert\le c_1$ for all complex numbers whose imaginary part is below $\tau$ in absolute value. For complex vectors $\lVert w\rVert^2$ is the sum of the squared absolute values of the entries.

(a) *Two layers that learn features.* Let $f(x;\theta)=\frac1m\sum_{j=1}^ma_j\,\varphi(w_j^\top x)$ with $\lVert x_i\rVert\le1$, and $\dot\theta_t=-m\nabla\mathcal{L}(\theta_t)$. In the norm $\max_j\max(\lvert a_j\rvert,\lVert w_j\rVert)$, and with $A=\max_j\lvert a_j(0)\rvert+c_0e_0T$, part 2 holds with

$$\delta=\min(1,\tau),\qquad G=(e_0+c_0+Ac_1)\,\max\bigl(c_0,(A+1)c_1\bigr).\tag{5}$$

(b) *Deep networks in the tangent-kernel scaling.* Let $L\ge2$, $h^{(1)}=d^{-1/2}\,W^{(1)}x$, $h^{(l)}=m^{-1/2}\,W^{(l)}\varphi(h^{(l-1)})$ for $2\le l\le L$, and $f=h^{(L)}\in\mathbb{R}$, with $m$ units in each hidden layer, $\lVert x_i\rVert\le\sqrt d$ and gradient flow. Let $s_0$ be the largest of the operator norms of $W^{(2)}_0,\ldots,W^{(L)}_0$, divided by $\sqrt m$, and

$$s=s_0+\frac{e_0\sqrt{T/2}+1}{\sqrt m},\qquad g=\sqrt L\;\max(1,c_0)\;\max(1,c_1s)^{L-1}.$$

In the Euclidean norm of all weights part 2 holds with

$$\delta=\min(1,\tau/g),\qquad G=g\,(e_0+\tau).\tag{6}$$

Let all weights start as independent standard normal numbers. Then $s_0\le3$ with probability at least $1-(L-1)\exp(-m/2)$. And for each $\xi>0$, $e_0$ is at most $c_0(1+\xi)$ plus the root mean square of the labels, with probability at least $1-\exp(-\xi^2/2)$.

So for a fixed activation, a fixed depth and labels with a bounded root mean square, the numbers $\delta$ and $G$ have bounds that contain neither the width nor the number of examples. In (a) this holds for each $T$ if the numbers $\lvert a_j(0)\rvert$ are bounded, and in (b) for all $T\le2m/e_0^2$ if $s_0$ is bounded.

**4. A summary of a size that does not depend on the width.** Take the networks in (a) with $\lvert a_j(0)\rvert\le A_0$, and let $e_1$ be the supremum of $e_0$ over these starts. It is at most $c_0A_0$ plus the root mean square of the labels, and it is the same number at every width. Let $A$, $G$ and $\varrho=\delta/G$ be the numbers of (a) with $A_0$ and $e_1$ in place of $\max_j\lvert a_j(0)\rvert$ and $e_0$. The losses at $q$ fixed times in $[0,T]$ are continuous functions of the start, and from them the loss at all times in $[0,T]$ can be computed with an error of at most $\varepsilon$ if

$$q\ge\Bigl(\frac T{\pi\varrho}+0.38\Bigr)\log\frac{(e_1+c_0+Ac_1)^2}\varepsilon .\tag{7}$$

The summary can also be computed at the start, without training. The loss and its first $q-1$ derivatives in the time at $t=0$ are enough if

$$q\ge\frac\Gamma2\,\log\frac{(\Gamma+1)\,(e_1+c_0+Ac_1)^2}{4\varepsilon},\qquad\Gamma=1.6\,\exp\Bigl(\frac{\pi T}{2\varrho}\Bigr).\tag{8}$$

This number does not depend on the width either, but it grows exponentially with the time.

**5. Until the loss is zero.** Write the loss as $\mathcal{L}(\theta)=\frac12\lVert u(\theta)\rVert^2$ with the vector $u(\theta)\in\mathbb{R}^n$ of the errors on the examples, divided by $\sqrt n$. Let $J$ be its matrix of derivatives, and let training be $\dot\theta_t=-\gamma\nabla\mathcal{L}(\theta_t)$ with a number $\gamma>0$. Put $Q=\gamma JJ^\top$. At a time $T_0$ let the least eigenvalue $\mu$ of $Q(\theta_{T_0})$ be positive. Suppose that at all points $\theta\in\mathbb{C}^p$ with $\lVert\theta-\theta_{T_0}\rVert<\delta$ the function $u$ is holomorphic and

$$\lVert Q(\theta)\rVert\le\kappa\mu,\qquad\lVert Q(\theta)-Q(\theta_{T_0})\rVert\le\frac\mu4,\qquad\lVert\gamma J(\theta)^\top r\rVert\le\beta\lVert r\rVert\ \text{ for all }r\in\mathbb{C}^n,\tag{9}$$

with the Euclidean norm on $\mathbb{C}^n$, the operator norm of $Q$ and the transpose without complex conjugation, and that $\lVert u(\theta_{T_0})\rVert\le\frac{\mu\delta}{8\beta}$. Then the path for *all* $t\ge T_0$ has at the accuracy $\varepsilon<\delta$ at most the dimension

$$\Bigl\lceil\bigl(0.41\,\log(1+3.7\,\kappa\,N)+0.29\bigr)\,(N+0.29)\Bigr\rceil,\qquad N=\log\frac\delta\varepsilon .\tag{10}$$

With the bound for $[0,T_0]$ and one more dimension this covers the whole run.

For the networks in (a) it is enough that $\mu$ is positive and that the loss has become small compared with it. Let also $\lvert\varphi''\rvert\le c_2$ in the strip, $A_1=1+\max_j\lvert a_j(T_0)\rvert$, $g_1^2=c_0^2+A_1^2c_1^2$ and $g_2^2=c_1^2+(c_1+A_1c_2)^2$. Then (9) holds with $\delta=\min\bigl(1,\tau,\frac\mu{8g_1g_2}\bigr)$, $\kappa=g_1^2/\mu$ and $\beta=\max(c_0,A_1c_1)$. The condition that is left is $\sqrt{2\mathcal{L}(\theta_{T_0})}\le\frac{\mu\delta}{8\beta}$. It does not contain the width. The number of examples enters through $\mu$. The trace of $Q$ is at most $g_1^2$, so $\kappa\ge n$. The condition is strong: the loss at $T_0$ has to be below a constant times $n^{-4}$.

**6. Gradient descent.** Let $\theta_{k+1}=\theta_k+\eta\,v(\theta_k)$, and let $v$ extend to a holomorphic map with $\lVert v\rVert\le G$ on the points of $\mathbb{C}^p$ whose distance from one of the iterates is less than $\delta$. For every $\eta>0$, the iterates up to the time $T=\eta k$ have at the accuracy $\varepsilon\le\delta$ at most the dimension

$$\Bigl(1+\frac{4T}\varrho\Bigr)\Bigl(2+\log_2\frac\delta\varepsilon\Bigr),\qquad\varrho=\frac\delta G .\tag{11}$$

For the networks in (a) the numbers (5) are allowed if the loss never exceeds its value at the start.

```figure
id: dimensions-of-a-training-path
title: How many principal components the path of training needs
about: Dots: the number of principal components that keep 121 points of the path of a two-layer network with 1024 units and 9216 weights within the accuracy, relative to the largest distance from the start, up to the time 400. The numbers for the hyperbolic tangent are the same at the widths 64 and 256. Curve: the bound of parts 1 and 2 without rounding, (T'/(πϱ) + 0.38) · ln(2M/ε), in the logarithmic time T' = ln 401, with the radius ϱ = 0.7 and the size M = 0.89 of the extent that were computed for the width 256.
x: correct digits of the path | 0 .. 5
y: dimensions | 0 .. 90
series: bound for tanh | (ln(401) / (0.7 * pi) + 0.38) * (ln(1.78) + x * ln(10))
series: tanh, measured | if(abs(x - 1) < 0.1, 2, if(abs(x - 2) < 0.1, 6, if(abs(x - 3) < 0.1, 9, if(abs(x - 4) < 0.1, 13, nan)))) | dots
series: ReLU, measured | if(abs(x - 1) < 0.1, 3, if(abs(x - 2) < 0.1, 7, if(abs(x - 3) < 0.1, 21, if(abs(x - 4) < 0.1, 82, nan)))) | dots
```

> [!notation]
> - $\varepsilon$ — the accuracy.
> - $T$ — the time up to which the network is trained.
> - $\mathbb{C}$ — the complex numbers.
> - $\zeta$ — a complex number.
> - $z$ — a complex time. The weights at this time are written $\theta_z$.
> - $\operatorname{Re}$ — the real part of a complex number.
> - $\operatorname{Im}$ — the imaginary part of a complex number.
> - $U$ — a region of complex times.
> - $\theta_\star$ — a fixed point near which the path stays.
> - $M$ — a bound on the distance from it.
> - $\Lambda$ — the hyperbolic length of the training time.
> - $q$ — the number of saved points.
> - $\alpha_j(t)$ — the weight of the saved point $j$ in the sum for the time $t$. The point was saved at the time $t_j$.
> - $\varrho_t$ — a radius of convergence at the time $t$. $\varrho$ is one that is the same at all times.
> - $v$ — the velocity of the weights as a function of the weights.
> - $\delta$ — the distance from the path within which the velocity is bounded. In part 5 it is the radius of the ball around $\theta_{T_0}$ in which (9) holds.
> - $G$ — a bound on the velocity.
> - $\tau$ — the half width of the strip in which the activation is holomorphic.
> - $c_0$ — a bound on the activation in the strip. $c_1$ is one on its derivative.
> - $e_0$ — the root of the mean square error at the start.
> - $e_1$ — the supremum of $e_0$ over the starts in part 4.
> - $a_j$ — the output weight of unit $j$.
> - $A$ — a bound on the output weights up to the time $T$.
> - $A_0$ — a bound on the output weights at the start.
> - $\Gamma$ — in (8) a bound on the ratio of the ends of the image of the training time in a half plane. In the proof of part 1 it is the ratio itself.
> - $h^{(l)}$ — the inputs of the units of layer $l$.
> - $s_0$ — the largest operator norm of a weight matrix after the first at the start, divided by $\sqrt m$.
> - $s$ — a bound on this number up to the time $T$, also for complex weights nearby.
> - $\xi$ — a positive number. In the proof it is also a small shift, the distance of a point of $V$ to the left of the imaginary axis, and the part of a straight line that has been passed.
> - $g$ — a bound on the gradient of the output of a deep network.
> - $u$ — the errors on the examples, divided by $\sqrt n$.
> - $J$ — the matrix of the derivatives of $u$ in the weights.
> - $\gamma$ — the factor in front of the gradient. It is the width $m$ in (a).
> - $Q$ — the matrix $\gamma JJ^\top$, a kernel matrix on the training examples.
> - $T_0$ — a time at which the loss has become small.
> - $\mu$ — the least eigenvalue of $Q$ at this time.
> - $\kappa$ — a bound on the norm of $Q$, divided by $\mu$.
> - $r$ — a vector with one entry for each example. In parts 3 and 5 for two layers $r_i$ is the error or the entry for the example $i$.
> - $\beta$ — a bound on the speed of the weights, divided by $\lVert u\rVert$.
> - $N$ — the logarithm of $\delta/\varepsilon$.
> - $c_2$ — a bound on the second derivative of the activation in the strip.
> - $A_1$, $g_1$, $g_2$ — the constants for two layers in part 5.

## Proof

**Part 1.** Let $\Psi$ be the conformal map of $U$ onto the right half plane with $\Psi(0)=1$ and $\Psi'(0)>0$. As $U$ is symmetric, the complex conjugate of $\Psi(\bar z)$ is another map with these properties. So the two are equal, $\Psi$ is real on the real points of $U$, and it increases on $[0,T]$. In the half plane the positive half line is a geodesic. So $[0,T]$ is mapped to an interval of positive numbers for which the ratio of the ends is $\Gamma=\exp(\Lambda)$.

The function $F(Y)=\theta_{\Psi^{-1}(Y)}-\theta_\star$ is holomorphic on the right half plane with $\lVert F\rVert\le M$. We use formula (6) of [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]]. It says that for a scalar function $F$ with $\lvert F\rvert\le M$ that is holomorphic for $\operatorname{Re}Y\ge0$, for different positive nodes $Y_1,\ldots,Y_q$, and for $Y>0$,

$$\Bigl\lvert F(Y)-\sum_{j=1}^q\nu_j(Y)F(Y_j)\Bigr\rvert\le M\lvert P(Y)\rvert,\qquad P(Y)=\prod_{j=1}^q\frac{Y-Y_j}{Y+Y_j},\quad\nu_j(Y)=\frac{2Y\,P(Y)}{(Y^2-Y_j^2)\,P'(Y_j)}.\tag{12}$$

Here $\nu_j(Y_j)=1$, which is the limit.

If $F$ is holomorphic for $\operatorname{Re}Y>0$ only, apply this to $F(Y+\xi)$ and let $\xi>0$ go to zero. If $F$ has values in $\mathbb{C}^p$, apply it to $\chi(F)$ for each linear map $\chi:\mathbb{C}^p\to\mathbb{C}$ of norm one. The $\nu_j$ are the same for all of them, so (12) holds with $\lVert\cdot\rVert$ in place of the absolute value. The proof of the same page gives $q$ different nodes in an interval with the ratio $\Gamma$ of its ends, with $\lvert P\rvert\le2\exp\bigl(-\frac{\pi^2q}{2\log(4\Gamma)}\bigr)$ on it, from the solution of Zolotarev's problem (Corollary 3.2 and Theorem 3.3 of [[beckermann2017singular]]). This is (2) with $t_j=\Psi^{-1}(Y_j)$ and $\alpha_j(t)=\nu_j(\Psi(t))$, because $\log(4\Gamma)=\Lambda+\log4$.

The $t_j$ are real times and the $\alpha_j(t)$ are real numbers. So the sum in (2) lies in the span of the $q$ real vectors $\theta_{t_j}-\theta_\star$, and with $q$ as in (1) the error is at most $\varepsilon$.

**Part 2.** *One function on all discs.* If the discs around $t<t'$ meet, then $t+\varrho_t>t'-\varrho_{t'}$. So the interval from $\max(t,t'-\varrho_{t'})$ to $\min(t',t+\varrho_t)$ is not empty. It lies in both discs and in $[0,T]$, so both extensions are equal to the path there. The intersection of the discs is connected, so they agree on all of it. Hence the path extends to the union $U$ of the discs. A vertical line meets $U$ in a union of intervals that are symmetric about the real axis, so in one interval. Shrinking these intervals contracts $U$ to an interval of the real axis. So $U$ is simply connected. It is bounded and symmetric, and part 1 applies.

*The length.* A region has at each point at most the hyperbolic density of any smaller region that contains the point (Schwarz and Pick). The disc of radius $\varrho_t$ has the density $2/\varrho_t$ at its centre. This gives (3).

*A constant radius.* We choose a smaller region with a simple conformal map. Let $\Upsilon=\frac{\pi T}{2\varrho}$ and $\omega=\exp(-\pi/2)$. Let $V$ be the set of the $\zeta$ with $\lvert\operatorname{Im}\zeta\rvert<\frac\pi2$ for which $\exp(\zeta)$ lies in the open disc with the diameter $(\omega,\exp(\Upsilon)/\omega)$. It contains $[0,\Upsilon]$. *Every point $\zeta$ of $V$ has a distance below $\frac\pi2$ from $[0,\Upsilon]$.* This is clear if $0\le\operatorname{Re}\zeta\le\Upsilon$. Let $\zeta=-\xi+\mathrm{i}\,\upsilon$ with $\xi>0$. The points of the disc have a real part above $\omega$, so $\cos\upsilon>\omega\exp(\xi)$. Hence $\xi<\frac\pi2+\log\cos\upsilon\le\frac\pi2-\frac{\upsilon^2}2$, and $\cos\upsilon>\omega$ gives $\upsilon^2<1.88$. So

$$\xi^2+\upsilon^2<\Bigl(\frac\pi2-\frac{\upsilon^2}2\Bigr)^2+\upsilon^2=\frac{\pi^2}4-\upsilon^2\Bigl(\frac\pi2-1-\frac{\upsilon^2}4\Bigr)\le\frac{\pi^2}4 .$$

The other end is the same, because $V$ does not change under $\zeta\mapsto\Upsilon-\zeta$. So with $\zeta=\frac{\pi z}{2\varrho}$ the region $V$ corresponds to a part of the union of the discs. The map

$$Y=\frac{\exp(\zeta)-\omega}{\exp(\Upsilon)/\omega-\exp(\zeta)}$$

takes $V$ one to one onto the right half plane, and $[0,\Upsilon]$ onto an interval for which the ratio of the ends is

$$\Gamma=\exp(\Upsilon)\Bigl(\frac{1-\omega\exp(-\Upsilon)}{1-\omega}\Bigr)^2\le\frac{\exp(\Upsilon)}{(1-\omega)^2}.$$

So $\frac2{\pi^2}\log(4\Gamma)\le\frac T{\pi\varrho}+\frac2{\pi^2}\log\frac4{(1-\omega)^2}$, and the last term is $0.3754$.

*A bounded velocity.* Let $t\in[0,T]$ and $\lvert z-t\rvert<\varrho=\delta/G$. The solution of $\frac{\mathrm{d}\vartheta}{\mathrm{d}\xi}=(z-t)\,v(\vartheta)$ with $\vartheta=\theta_t$ at $\xi=0$ moves by at most $\lvert z-t\rvert\,G<\delta$ for $0\le\xi\le1$. So it stays in a compact part of the ball in which $v$ is holomorphic, it exists up to $\xi=1$, and its value $\theta_z$ there is holomorphic in $z$, because the equation is. For a real $z\in[0,T]$ it is the path. So the path extends to the discs of radius $\varrho$, with $\lVert\theta_z-\theta_t\rVert<\delta$ and $\lVert\theta_t-\theta_{T/2}\rVert\le\frac12GT$.

**Part 3 (a).** The equations of training are

$$\dot a_j=-\frac1n\sum_{i=1}^nr_i\,\varphi(w_j^\top x_i),\qquad\dot w_j=-\frac1n\sum_{i=1}^nr_i\,a_j\,\varphi'(w_j^\top x_i)\,x_i,\qquad r_i=f(x_i;\theta)-y_i .\tag{13}$$

The loss does not increase, so on the real path the root of the mean of the $r_i^2$ is at most $e_0$. Hence $\lvert\dot a_j\rvert\le c_0e_0$ and $\lvert a_j\rvert\le A$ up to the time $T$. The right sides of (13) also make sense for complex weights. Let a complex point have a distance less than $\delta\le\min(1,\tau)$ from the path. Then the imaginary part of $w_j^\top x_i$ is below $\tau$, and $\lvert a_j\rvert<A+1$. Compared with the point of the path, each $a_j\varphi(w_j^\top x_i)$ changes by at most $c_0+Ac_1$, so each $r_i$ does. So the root of the mean of the $\lvert r_i\rvert^2$ is at most $e_0+c_0+Ac_1$, and (13) gives $\lVert v\rVert\le G$.

**Part 3 (b).** *On the path.* Along gradient flow $\dot{\mathcal{L}}=-\lVert v\rVert^2$. So the path has a length of at most

$$\int_{[0,T]}\lVert v\rVert\,\mathrm{d}t\le\Bigl(T\int_{[0,T]}\lVert v\rVert^2\,\mathrm{d}t\Bigr)^{1/2}\le\sqrt{T\,\mathcal{L}(\theta_0)}=e_0\sqrt{T/2}.\tag{14}$$

Hence $\lVert W^{(l)}\rVert\le s\sqrt m$ for $l\ge2$ at all complex points with a distance less than $\delta\le1$ from the path. Let $\theta$ be a point of the path, $\theta'$ a complex point with $\lVert\theta'-\theta\rVert<\delta$, and mark with a prime what belongs to $\theta'$. Let $\Xi^{(l)}=W'^{(l)}-W^{(l)}$, $c=\max(1,c_0)$ and $c_\star=\max(1,c_1s)$.

*Forward.* We show by induction that for one input $x$ with $\lVert x\rVert\le\sqrt d$

$$\lVert h'^{(l)}-h^{(l)}\rVert\le c\sum_{k=1}^lc_\star^{\,l-k}\lVert\Xi^{(k)}\rVert\le c\,\sqrt l\;c_\star^{\,l-1}\lVert\theta'-\theta\rVert\le g\,\lVert\theta'-\theta\rVert<\tau .\tag{15}$$

The second inequality is that of Cauchy and Schwarz. For $l=1$ the first one is clear. Let (15) hold for some $l<L$. Then each entry of $h'^{(l)}$ has a distance below $\tau$ from the real number $h^{(l)}_j$. So $\varphi$ is defined there, and $\varphi(h'^{(l)})$ differs from $\varphi(h^{(l)})$ by at most $c_1\lvert h'^{(l)}_j-h^{(l)}_j\rvert$ in the entry $j$, because the strip is convex. As $\lVert\varphi(h^{(l)})\rVert\le c_0\sqrt m$,

$$h'^{(l+1)}-h^{(l+1)}=m^{-1/2}\Bigl(W'^{(l+1)}\bigl(\varphi(h'^{(l)})-\varphi(h^{(l)})\bigr)+\Xi^{(l+1)}\varphi(h^{(l)})\Bigr)$$

has at most the norm $c_1s\,\lVert h'^{(l)}-h^{(l)}\rVert+c_0\lVert\Xi^{(l+1)}\rVert$. This is (15) for $l+1$. For $l=L$ it says that the output changes by less than $\tau$. So the root of the mean square of the errors at $\theta'$ is at most $e_0+\tau$.

*Backward.* Let $\rho^{(l)}$ be the vector of the derivatives of $f$ in $h^{(l)}$ at the point $\theta'$. Then $\rho^{(L)}=1$, and $\rho^{(l)}$ is $m^{-1/2}\,W'^{(l+1)\top}\rho^{(l+1)}$ with each entry multiplied by $\varphi'(h'^{(l)}_j)$. So $\lVert\rho^{(l)}\rVert\le(c_1s)^{L-l}$. The derivative of $f$ in $W^{(l)}$ is $m^{-1/2}\rho^{(l)}\varphi(h'^{(l-1)})^\top$ for $l\ge2$, and $d^{-1/2}\rho^{(1)}x^\top$ for $l=1$. By (15) the entries of $h'^{(l-1)}$ lie in the strip, so $\lVert\varphi(h'^{(l-1)})\rVert\le c_0\sqrt m\le c\sqrt m$. So the squared norm of the gradient of $f$ is at most $\sum_{l=1}^Lc_\star^{2(L-l)}c^2\le g^2$. The velocity is minus the mean over the examples of the error multiplied by this gradient, so $\lVert v\rVert\le g(e_0+\tau)$.

*At the start.* An $m\times m$ matrix of independent standard normal numbers has an operator norm of at least $3\sqrt m$ with probability at most $\exp(-m/2)$. The reason is that the mean of this norm is at most $2\sqrt m$ (Gordon's inequality) and that the norm is a Lipschitz function of the entries with the constant one. The same is true for a vector with $m$ such entries. There are $L-1$ matrices after the first. Given the layers before it, the vector of the outputs on the examples, divided by $\sqrt n$, is a linear function of $W^{(L)}_0$. The matrix of this function has rows $\varphi(h^{(L-1)})^\top/\sqrt{nm}$, so its Frobenius norm is at most $c_0$. So the norm of this vector has a mean of at most $c_0$ and exceeds it by $c_0\xi$ with probability at most $\exp(-\xi^2/2)$, by the concentration of Lipschitz functions of a Gaussian vector.

*Without the width.* In (a) the outputs at the start are at most $c_0\max_j\lvert a_j(0)\rvert$, so $e_0$ is at most this number plus the root mean square of the labels. In (b) $T\le2m/e_0^2$ gives $e_0\sqrt{T/2}\le\sqrt m$ and so $s\le s_0+2$.

**Part 4.** In the proof of part 2 the region $V$ depends on $T$ and $\varrho$ only. By the proof of part 3 (a) the loss extends to it as a holomorphic function with an absolute value of at most $\frac12(e_1+c_0+Ac_1)^2$. So (2) holds for the loss with this bound in place of $M$, and with times and functions $\alpha_j$ that are the same for all these starts. For a fixed time the loss is a continuous function of the start.

The outputs at the start are the mean over the units of the vectors with the entries $a_j\varphi(w_j^\top x_i)$. A norm is convex, so $e_0$ is at most the supremum for networks with one unit. And $m$ equal units have the outputs of one. So $e_1$ is the same at every width.

For the summary at the start let $\Gamma_0$ be the ratio of the ends of the image of $[0,T]$ in the proof of part 2, which is at most the $\Gamma$ in (8), because $(1-\omega)^{-2}<1.6$. Let $Y_0>0$ be the image of $t=0$. The map $\psi=\frac{Y-Y_0}{Y+Y_0}$ takes the half plane to the unit disc, the time zero to zero, and $[0,T]$ to $[0,r_0]$ with $r_0=\frac{\Gamma_0-1}{\Gamma_0+1}$. As a function of $\psi$ the loss is a power series. By Cauchy's estimate its coefficients are at most $M_0=\frac12(e_1+c_0+Ac_1)^2$ in absolute value, so its first $q$ terms give the loss on $[0,T]$ with an error of at most

$$\frac{M_0\,r_0^q}{1-r_0}=\frac{(\Gamma_0+1)M_0}2\,\exp\Bigl(-q\log\frac{\Gamma_0+1}{\Gamma_0-1}\Bigr)\le\frac{(\Gamma+1)M_0}2\,\exp\Bigl(-\frac{2q}\Gamma\Bigr)\le\varepsilon .$$

As $\psi$ is a fixed function of the time that is zero at $t=0$ and has a derivative there that is not zero, the first $q$ coefficients are fixed linear combinations of the loss and its first $q-1$ derivatives in the time. These are explicit continuous functions of the start.

**Part 5.** We may take $T_0=0$. Write $\bar\theta$, $\bar u$ and $\bar Q$ for the values at this time.

*A sector and a disc.* Follow the equation $\frac{\mathrm{d}\theta}{\mathrm{d}z}=-\gamma J^\top u$ along a ray from zero, on which $z/\lvert z\rvert$ is constant. As long as $\lVert\theta-\bar\theta\rVert<\delta$, the derivative of $u$ in the length $\lvert z\rvert$ is $-\frac z{\lvert z\rvert}Qu$. Let $\langle r,r'\rangle$ be the sum of the products of the conjugated entries of $r$ with the entries of $r'$. The matrix $\bar Q$ is real and symmetric with eigenvalues of at least $\mu$, so $\langle u,\bar Qu\rangle\ge\mu\lVert u\rVert^2$ also for complex $u$. So for $\operatorname{Re}z\ge\frac12\lvert z\rvert$

$$\frac12\frac{\mathrm{d}}{\mathrm{d}\lvert z\rvert}\lVert u\rVert^2\le-\frac{\operatorname{Re}z}{\lvert z\rvert}\,\langle u,\bar Qu\rangle+\frac\mu4\lVert u\rVert^2\le-\Bigl(\frac{\operatorname{Re}z}{\lvert z\rvert}-\frac14\Bigr)\mu\,\lVert u\rVert^2 .\tag{16}$$

So $\lVert u\rVert\le\lVert\bar u\rVert\exp(-\mu\lvert z\rvert/4)$, and the way from $\bar\theta$ is at most $\frac{4\beta\lVert\bar u\rVert}\mu\le\frac\delta2$. In every other direction $\lVert u\rVert\le\lVert\bar u\rVert\exp(\kappa\mu\lvert z\rvert)$, and for $\lvert z\rvert\le\frac1{\kappa\mu}$ the way is at most $(\mathrm{e}-1)\frac{\beta\lVert\bar u\rVert}{\kappa\mu}\le\frac{(\mathrm{e}-1)\delta}{8\kappa}<\frac\delta2$, because $\kappa\ge1$. So on each of these rays the solution stays in the ball of radius $\frac\delta2$ and exists all the way. As in part 2 its value at the end of the ray is holomorphic in the end. The union $D$ of the open sector $\operatorname{Re}z>\frac12\lvert z\rvert$, whose half angle is $\frac\pi3$, and the open disc of radius $\frac1{\kappa\mu}$ contains with each point the way to it from zero. So this defines one holomorphic function $\theta_z$ on $D$ with $\lVert\theta_z-\bar\theta\rVert\le\frac\delta2$, which is the path for $z>0$.

*The end of training.* On the real axis the rate in (16) is $\frac34\mu$. So the way that is left after the time $t$ is at most $\frac{4\beta\lVert\bar u\rVert}{3\mu}\exp(-\frac34\mu t)\le\frac\delta6\exp(-\frac34\mu t)$. Hence the path has a limit $\theta_\infty$ with $\lVert\theta_\infty-\bar\theta\rVert\le\frac\delta6$. If $\varepsilon\ge\frac\delta6$, the point $\theta_\infty$ alone is enough. If not, it is enough after the time $t_\circ=\frac4{3\mu}\log\frac\delta{6\varepsilon}$, and it remains to treat $[0,t_\circ]$.

*Until then.* Let $r_1=\frac{\sin15^\circ}{\kappa\mu\,\sin45^\circ}=\frac{0.366\ldots}{\kappa\mu}$. The open sector with the vertex $-r_1$ and the half angle $\frac\pi4$ lies in $D$: by the law of sines its sides meet those of the sector of $D$ at the distance $\frac1{\kappa\mu}$ from zero, and the two triangles before that lie in the disc. The map $Y=(z+r_1)^2$ takes this smaller sector to the right half plane. So the hyperbolic length of $[0,t_\circ]$ in it is $2\log(1+t_\circ/r_1)$, and $\frac{t_\circ}{r_1}\le3.7\,\kappa\,N$. We apply part 1 with $\theta_\star=\theta_\infty$ and $M=\frac\delta2+\frac\delta6=\frac{2\delta}3$. The subspace in part 1 contains $\theta_\star$, so it is also right for $t\ge t_\circ$. Its dimension is at most

$$\Bigl\lceil\frac2{\pi^2}\bigl(2\log(1+3.7\,\kappa\,N)+\log4\bigr)\log\frac{4\delta}{3\varepsilon}\Bigr\rceil,$$

with $\frac4{\pi^2}<0.41$, $\frac2{\pi^2}\log4<0.29$ and $\log\frac43<0.29$. Two affine subspaces lie in one whose dimension is at most the sum of theirs plus one. This gives the statement about the whole run.

*Two layers.* Let $u_i=(f(x_i;\theta)-y_i)/\sqrt n$ and $\gamma=m$. Then $Q=\frac1{nm}\sum_jJ_jJ_j^\top$, where $J_j$ is the part of $J$ that belongs to the unit $j$, multiplied by $m\sqrt n$. It has for each example $i$ the row with the entries $\varphi(w_j^\top x_i)$ and $a_j\varphi'(w_j^\top x_i)\,x_i^\top$. At a complex point with a distance less than $\delta\le\min(1,\tau)$ each row has at most the norm $g_1$, so $\lVert J_j\rVert\le\sqrt n\,g_1$ and $\lVert Q\rVert\le g_1^2$. The rows change by at most $g_2\delta$, so $\lVert Q-\bar Q\rVert\le2g_1g_2\delta\le\frac\mu4$. And $\gamma J^\top r$ has for the unit $j$ the entries $\frac1{\sqrt n}\sum_ir_i\varphi(w_j^\top x_i)$ and $\frac1{\sqrt n}\sum_ir_ia_j\varphi'(w_j^\top x_i)x_i$, of norm at most $\beta\lVert r\rVert$.

**Part 6.** Let $\theta_k(\zeta)$ be the iterates from $\theta_0$ of the rule with $\zeta\eta$ in place of $\eta$, for a complex number $\zeta$. If $k\lvert\zeta\rvert\eta<\varrho$, the first $k$ steps stay in the ball of radius $\delta$ around $\theta_0$. So $\theta_k(\zeta)$ is holomorphic for $\lvert\zeta\rvert<\frac\varrho{k\eta}$, with $\lVert\theta_k(\zeta)-\theta_0\rVert\le\delta$. By Cauchy's estimate its power series $\theta_0+\sum_{i\ge1}\zeta^iZ_{k,i}$ has $\lVert Z_{k,i}\rVert\le\delta\,(k\eta/\varrho)^i$. For $k\eta\le\frac\varrho2$ and $\zeta=1$ the terms with $i>q$ add up to at most $\delta2^{-q}$.

*For each $i$, the vector $Z_{k,i}$ is a polynomial in $k$ of degree at most $i$ that is zero at $k=0$.* Let $F(\theta,\zeta)$ be holomorphic near $\theta=\theta_0$ and $\zeta=0$. Then $F(\theta+\zeta\eta v(\theta),\zeta)-F(\theta,\zeta)$ is $\zeta$ times a function of the same kind. So by induction the finite difference of order $l$ of the sequence $\theta_k(\zeta)$ at $k=0$ is $\zeta^l$ times a function that is holomorphic near $\zeta=0$. By Newton's formula $\theta_k(\zeta)$ is the sum over $l$ of these differences times $\binom kl$, so only $l\le i$ contribute to $Z_{k,i}$. The coefficients of the polynomials are real vectors.

So the first $k_0=\lfloor\frac\varrho{2\eta}\rfloor$ steps stay within $\delta2^{-q}$ of $\theta_0$ plus a polynomial in $k$ of degree $q$ without a constant term, that is, of an affine subspace of dimension $q$. Take $q=\lceil\log_2\frac\delta\varepsilon\rceil$. If $k_0\ge1$, then $k_0\ge\frac\varrho{4\eta}$, and at most $1+\frac{4T}\varrho$ such pieces cover the run. Together they lie in an affine subspace whose dimension is at most this number times $q+1\le2+\log_2\frac\delta\varepsilon$. If $k_0=0$, then the run has $\frac T\eta<\frac{2T}\varrho$ steps, and (11) is larger than this.

For the networks in (a), if the loss stays below its value at the start, each step changes $a_j$ by at most $\eta c_0e_0$, and the proof of part 3 (a) applies around each iterate. $\square$

> [!notation]
> - $\Psi$ — a conformal map onto the right half plane.
> - $\Gamma_0$ — the ratio of the ends of the image of the training time for the region $V$.
> - $Y_0$ — the image of the time zero.
> - $\psi$ — a map of the half plane onto the unit disc. $r_0$ is the image of the time $T$.
> - $M_0$ — a bound on the loss at the complex times.
> - $F$ — a function on the half plane or on the weights.
> - $Y$ — a point of the right half plane. $Y_j$ are the nodes.
> - $\nu_j(Y)$ — the weight of the node $j$.
> - $P$ — a product that is small on an interval. It has the absolute value one on the imaginary axis.
> - $\chi$ — a linear map with complex values.
> - $\Upsilon$ — the time $T$ in units of $2\varrho/\pi$.
> - $\omega$ — the number $\exp(-\pi/2)$.
> - $V$ — a region of complex numbers.
> - $\upsilon$ — the imaginary part of a point of $V$.
> - $\vartheta$ — a solution along a straight line in complex time.
> - $\Xi^{(l)}$ — the change of the weight matrix of layer $l$.
> - $c$ — the number $\max(1,c_0)$.
> - $c_\star$ — the number $\max(1,c_1s)$.
> - $\rho^{(l)}$ — the derivatives of the output in the inputs of the units of layer $l$.
> - $D$ — the union of a sector and a disc.
> - $\theta_\infty$ — the limit of the weights.
> - $t_\circ$ — the time after which the weights are within $\varepsilon$ of the limit.
> - $r_1$ — the shift of a vertex.
> - $Z_{k,i}$ — the coefficient of order $i$ of the iterate $k$ in the scale of the step.
> - $k_0$ — the number of steps in one piece of the run.

## Remarks

- **What it means.** To know the weights of an analytic network at all times of a run up to some digits, it is enough to save them at a few times. How many are enough is bounded by a property of the run in time: the length of the training time, measured in radii of convergence, times the number of digits, up to a constant. The width does not enter this bound. It is an upper bound only, and a path can need fewer dimensions. The factor $\frac1\pi$ in (4) is the best possible one: some paths of gradient flow need as many dimensions, up to a factor close to one ([[The bound on the dimension of a training path from complex times has the best possible constant]]). Once the loss is small and the kernel matrix has a positive least eigenvalue, the radius grows in proportion to the time, and the bound stays below the number (10) for all times.
- **Exact and approximate states.** For a network with two layers, one output and an analytic activation that is not affine, and for almost every training set, a continuous state that predicts the loss curve exactly has at least as many numbers as there are weights that the data see ([[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]]). By part 4, if the activation is also bounded and holomorphic in a strip and the output weights at the start are bounded, a number of values that does not grow with the width predicts it up to a fixed error and a fixed time. The derivatives of the loss at the start are such values, and one can compute them without training.
- **In a network.** In the experiment on this page a two-layer network with $8$ inputs learns $32$ examples up to the time $400$. At the accuracy $10^{-4}$, relative to the largest distance from the start, $13$ principal components are enough for its path at each of the widths $16$, $64$, $256$ and $1024$, that is, for $144$ to $9216$ weights. This is an upper bound on the dimension as it is defined above. We also solved the equations in complex time at the widths $16$, $64$ and $256$. As a function of $\log(1+t)$ the path extends to the distance $0.7$ from the real interval, and on this region part 1 bounds the dimension by $31$. At the accuracy $10^{-2}$ the numbers are $6$ and $17$. Up to the times $4$, $40$ and $400$ the network with $256$ units needs $4$, $8$ and $13$ components at the accuracy $10^{-4}$, about as many more for each factor of ten. From $14$ saved points formula (2) rebuilds the path with an error of $0.001$ of its extent, where (2) promises $0.02$. The complex solution was computed along lines, and from them back to real times, where it agrees with the path. This is numerical evidence for the region and not a proof.
- **The constants in (5) and (6) are for the worst case.** For the network in the experiment (5) gives a bound of the order $10^9$, far more than there are weights. In (5) the bound also grows with a power of $T$, because $A$ does. What parts 3 to 6 show is that no constant grows with the width, in (b) up to a time in proportion to it. The constants in (6) grow with the depth. A useful bound for a given run has to be computed from its own region of complex times.
- **Independence of the width alone is cheap.** By (14) the path of gradient flow has the length $e_0\sqrt{T/2}$ at most in the Euclidean norm, and the path in (a) in the Euclidean norm divided by $\sqrt m$. So $\lceil e_0\sqrt{T/2}/(2\varepsilon)\rceil$ of its points come within $\varepsilon$ of all others, for every activation and every architecture. This number grows like $1/\varepsilon$, and (1) like $\log(1/\varepsilon)$.
- **ReLU.** The ReLU is not analytic, and the theorem does not apply to it. At the accuracy $10^{-4}$ $82$ principal components are enough for the $121$ computed points of the path of the same network with this activation at the width $1024$, and at least $75$ are needed. The path has jumps in its velocity and is hard to compute to this accuracy, so these numbers are rough. At the accuracy $10^{-2}$ it is $7$, about as many as with the hyperbolic tangent.
- **Stochastic gradients.** With fresh noise in every step the statement is false. The path of a random walk in high dimensions has a variance outside its first $q$ principal components of about $\frac6{\pi^2q}$ of the whole ([[antognini2018pca]]). So the number of dimensions grows like $1/\varepsilon^2$, with $\varepsilon$ relative to the size of the path, until it reaches the number of steps. It is different if the batches come in the same order in each epoch, because then one epoch is one holomorphic map. If the velocity of every batch is bounded by $G$ as in part 6 and an epoch takes at most the time $\frac\delta{2G}$, part 6 holds for the weights at the ends of the epochs, with an epoch in place of a step and $\frac\delta2$ in place of $\delta$.
- **It does not explain generalization.** With at most $d$ inputs that are orthonormal, gradient flow on a linear model from zero moves on a straight line to a point that fits all labels, also random ones. So a path of dimension one can end at any test error, and no bound on the test error follows from the dimension of the path alone. In the experiment $16$ principal components are enough for the network with random labels at the accuracy $10^{-4}$, in place of $13$.
- **Large steps.** (11) says something only if the step is small compared with $\varrho$. Otherwise the number of steps is the better bound.

## What is known

- **Part 1 is known in substance.** For functions that are bounded and holomorphic on a region, Fisher and Micchelli showed in 1980 that on a compact set the best space of $q$ functions has an error equal to the smallest maximum of a product with $q$ zeros, like $P$ in the proof, and Widom had found the rate in 1972 (both as quoted in [[prokhorov2009ratios]]). Formula (2) is this fact for each linear function of the weights. In the reduction of models of differential equations, [[henriquez2026fast]] prove for a discretized linear parabolic equation that the projection of the whole path to the best space of $q$ dimensions has an error that is exponentially small in $q$. The analytic function there is the Laplace transform of the source, and the rate depends on the mesh. The nodes in part 1 come from bounds on Zolotarev's numbers by [[beckermann2017singular]].
- **What is new here** is what follows for training: radii of convergence that do not contain the width (part 3), summaries of the loss of a size that does not depend on it (part 4), the end of training (part 5) and gradient descent (part 6). We found no earlier bound on the distance of the whole path of a nonlinear network from a subspace whose dimension grows only like the logarithm of the accuracy and does not contain the width. The search covered machine learning, approximation theory, the reduction of models and the theory of near-identity maps, and it can have missed something.
- **Analytic functions of time and complex times.** [[quinn2019chebyshev]] use an ellipse of holomorphy for the predictions of a model as a function of the time of an experiment, with fixed parameters. [[yarotsky2026gradient]] expand the loss as a formal power series in the training time. [[park2024absence]] takes the time in the complex numbers for another question: whether gradient flow has a formula.
- **Linear models and lazy training.** For gradient descent on a linear model, [[mao2025analytical]] bound the eigenvalues of a part of the covariance matrix of the residuals, over all steps and over random starts. Their bound (Lemma 1), for squares of distances, has the same form with the logarithm of the condition number in place of $\Lambda$. In the lazy regime the path stays close to that of a linear model ([[chizat2019lazy]], Theorems 2.2 and 2.4), which lies in an affine subspace with at most as many dimensions as there are examples, for one output.
- **Steps.** That the finite differences of the iterates of an analytic map near the identity become exponentially small, up to an order in proportion to the radius divided by the step, is in the proof of Theorem 3 of [[gelfreich2026discrete]]. They also put a complex factor in front of the step, as part 6 does.
- **Few directions in the weights.** For deep linear networks with a target of the rank $r_0$ and an orthogonal start, the whole path of gradient descent lies exactly in a subspace of dimension $L(4r_0^2+1)$, whatever the size of the matrices (from [[yaras2024compressible]], Theorem 2.1). For two layers with a smooth activation and a trained first layer, [[xu2026emergent]] bound the part of each single step outside a fixed block, whose size grows with the width (Theorem 3.5).
- **Measurements.** Few principal components hold most of the variance of a training path ([[li2023low]], [[antognini2018pca]]). [[brokman2024enhancing]] model the course of each weight as a scaled and shifted copy of one of a few reference weights, which is a special case of the form of (2). The predictions of many networks during training lie near a set of few dimensions ([[mao2024training]]).
