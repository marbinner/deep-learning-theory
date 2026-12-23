---
type: result
summary: "For long times and many digits, gradient flow can need as many dimensions as the bound from complex times allows, up to a factor close to one. A diagonal linear network with a suitable start reaches the bound of its own region."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: training-paths-with-many-dimensions
assumes: ["[[Gradient flow (definition)]]", "[[Squared loss]]"]
independent-of: [regime]
uses: ["[[At every width the path of training with a bounded analytic activation stays near a subspace of few dimensions]]"]
proof-uses: ["[[At every width the path of training with a bounded analytic activation stays near a subspace of few dimensions]]", "[[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]]"]
models: ["[[Diagonal linear network]]"]
about: ["[[Effective dimension of the training trajectory]]"]
review: draft
---

The dimension of a path $\theta_t$, $0\le t\le T$, at the accuracy $\varepsilon$ is the least dimension of an affine subspace from which no point of the path is farther away than $\varepsilon$. By [[At every width the path of training with a bounded analytic activation stays near a subspace of few dimensions|the theorem on analytic networks]] it is limited by the number of radii of convergence that fit into the training time, multiplied by the number of correct digits. This page shows that the factor $\frac1\pi$ in this bound is the best possible one, also if the path is one of gradient flow. The bound itself is not the best one for very long times. Then it is better to cut the time into pieces, as in the proof of (3).

We say that a training rule $\dot\theta_t=v(\theta_t)$ *has the constants $(\delta,G)$ up to $T$* if $v$ extends to a holomorphic map with $\lVert v\rVert\le G$ on the points of $\mathbb{C}^p$ whose distance from the path up to the time $T$ is less than $\delta$. Then every point of the path has a radius of convergence of at least $\varrho=\delta/G$, and by formula (4) of that page the dimension is, in every norm of that page and for $\varepsilon<GT+2\delta$, at most

$$\Bigl\lceil\Bigl(\frac T{\pi\varrho}+0.38\Bigr)\log\frac{GT+2\delta}\varepsilon\Bigr\rceil .\tag{1}$$

**1. Gradient flows that need as many.** Let $\delta,G>0$, $0<\beta\le1$ and $T\ge(1+\beta)\varrho$. For all $\varepsilon>0$ there is a real-analytic loss $\mathcal{L}\ge0$ on some $\mathbb{R}^p$ and a start, for which gradient flow has the constants $(\delta,G)$ up to $T$ in the Euclidean norm, and its path has at the accuracy $\varepsilon$ at least the dimension

$$\frac T{\pi\,(1+\beta)^2\,\varrho}\;\log\frac{0.14\,\beta^{7/2}\,\delta}\varepsilon-3 .\tag{2}$$

So the largest dimension at the accuracy $\varepsilon$ of a path of gradient flow with the constants $(\delta,G)$ up to $T$ in the Euclidean norm, for all numbers of weights and all losses, is

$$\Bigl(\frac1\pi+o(1)\Bigr)\,\frac T\varrho\,\log\frac\delta\varepsilon\qquad\text{for }\frac T\varrho\to\infty\text{ and }\frac\varepsilon\delta\to0 .\tag{3}$$

The same is true for all training rules in place of gradient flows. If $\log\frac T\varrho$ is not small compared with $\log\frac\delta\varepsilon$, then (3) is smaller than (1). The proof gets it from (1) for short pieces of the path.

**2. A network.** Let $f(x)=\sum_{i=1}^pw_i^2x_i$ be a diagonal linear network, trained by gradient flow on the loss $\frac14\sum_{i=1}^p(f(x_i)-1)^2$ of the $p$ unit vectors as inputs. Measure distances by the largest change of a weight. If all weights start in $(0,1)$, then training has the constants $\delta=\frac12$, $G=5$ for every $p$ and up to every time. For each $T$ and $\varepsilon$ we can choose a number $p$ of weights and a start for which the path has at the accuracy $\varepsilon$ the dimension

$$\Bigl(\frac2{\pi^2}+o(1)\Bigr)\,T\,\log\frac1\varepsilon\qquad\text{for }T\to\infty,\ \varepsilon\to0\text{ with }\log T=o\bigl(\log\tfrac1\varepsilon\bigr).\tag{4}$$

It is at most this for all starts in $(0,1)$ and all $p$. The network does not reach the bound (1) with $\varrho=\frac1{10}$, which is larger by a factor of about $5\pi$. It reaches the bound of its own region of complex times, whose radius is $\frac\pi2$. Other starts can need far fewer dimensions. If all weights start at the same number, the path is a part of a straight line.

**3. Linear least squares.** Let $\dot\theta_t=-A^\top(A\theta_t-y)$ with the limit $\theta_\infty$, $r_0=\lVert\theta_0-\theta_\infty\rVert$ in the Euclidean norm, and let $\kappa$ be the ratio of the largest and the least positive eigenvalue of $A^\top A$. For $0<\varepsilon<r_0$ the path for all $t\ge0$ has at most the dimension

$$\min\Bigl(\Bigl\lceil\frac2{\pi^2}\log(4\kappa)\,\log\frac{2r_0}\varepsilon\Bigr\rceil,\ \Bigl\lceil\frac{r_0^2}{2\varepsilon^2}\Bigr\rceil-1\Bigr).\tag{5}$$

Let $N_0=1+\frac2{\pi^2}\log\kappa\,\log\frac{r_0}\varepsilon$ and $4N_0^{3/2}\varepsilon<r_0$. Then there is a problem of this kind for which it is at least

$$\Bigl\lfloor\frac2{\pi^2}\,\log\kappa\;\log\frac{r_0}{4N_0^{3/2}\varepsilon}\Bigr\rfloor .\tag{6}$$

```figure
id: training-path-with-many-dimensions
title: A path of gradient flow whose dimension grows like the bound
about: Dots: the number of principal components, with one more for the clock, that keep every point of the path of gradient flow on the loss (7) of the proof within the accuracy, for δ = G = 1, β = 0.5, 100 circles and the time T = 60. Curves: the bounds (1) and (2) without rounding. For a smaller β the slope of the lower bound comes closer to that of the upper one, but the line starts lower, so this helps only for many digits.
x: correct digits of the path | 2 .. 7
y: dimensions | 0 .. 400
series: upper bound (1) | (60 / pi + 0.38) * (ln(62) + x * ln(10))
series: lower bound (2) | max(0, 60 / (2.25 * pi) * (ln(0.14 * 0.5^3.5) + x * ln(10)) - 3)
series: measured | if(abs(x - 3) < 0.1, 25, if(abs(x - 4) < 0.1, 43, if(abs(x - 5) < 0.1, 63, if(abs(x - 6) < 0.1, 83, if(abs(x - 7) < 0.1, 103, nan))))) | dots
```

> [!notation]
> - $\varepsilon$ — the accuracy.
> - $T$ — the time up to which the network is trained.
> - $v$ — the velocity of the weights as a function of the weights.
> - $\mathbb{C}$ — the complex numbers.
> - $\delta$ — the distance from the path within which the velocity is bounded.
> - $G$ — a bound on the velocity.
> - $\varrho$ — the number $\delta/G$, a radius of convergence of the path.
> - $\beta$ — a number that can be chosen small.
> - $A$ — the matrix of a least squares problem.
> - $\theta_\infty$ — the limit of the weights.
> - $r_0$ — the distance from the start to the limit.
> - $\kappa$ — the ratio of the largest and the least positive eigenvalue.
> - $N_0$ — an upper bound for the number of eigenvalues that the example needs.

## Proof

**Part 1.** *Every curve with a clock is a path of gradient flow.* The idea is to give the loss one more coordinate $s$ that increases at a constant speed, and to let it push the other coordinates along a given curve. A feedback on the clock comes from the dependence of the loss on $s$. On the curve a function of $s$ alone cancels it, and near the curve it is small if the curve bends little.

In the units $\delta$ for the weights, $\varrho$ for the time and $\delta G$ for the loss we have $\delta=G=\varrho=1$. Let $\sigma=\frac1{1+\beta}$ and $S=\sigma T\ge1$. For $k=1,\ldots,q$ let

$$\omega_k=\frac{2\pi k}S,\qquad a_k=a\,\exp(-(1+\beta)\,\omega_k),\qquad a^2=\frac{9\beta^7}{16S},\qquad E=\sum_{k=1}^q\omega_k^2a_k^2 .$$

The weights are $s$ and the pairs $(\xi_k,\zeta_k)$, and the loss is

$$\mathcal{L}(s,\xi,\zeta)=-\sigma\Bigl((1+E)\,s+\sum_{k=1}^q\omega_ka_k\bigl(\zeta_k\cos\omega_ks-\xi_k\sin\omega_ks\bigr)\Bigr).\tag{7}$$

Let $\chi(s)$ be the vector with the pairs $(a_k\cos\omega_ks,\,a_k\sin\omega_ks)$, $\chi'$ and $\chi''$ its derivatives, and $\cdot$ the sum of the products of the coordinates, without complex conjugates. For all complex $s$ we have $\chi'\cdot\chi'=E$ and $\chi\cdot\chi''=-E$. So gradient flow is

$$(\dot\xi,\dot\zeta)=\sigma\chi'(s),\qquad\dot s=\sigma\bigl(1+((\xi,\zeta)-\chi(s))\cdot\chi''(s)\bigr),\tag{8}$$

and $s=\sigma t$, $(\xi,\zeta)=\chi(\sigma t)$ is a path of it.

*The constants.* If $\lvert\operatorname{Im}s\rvert\le1$, then $\lvert\cos\omega s\rvert^2+\lvert\sin\omega s\rvert^2=\cosh(2\omega\operatorname{Im}s)\le\exp(2\omega)$. So

$$\lVert\chi'(s)\rVert^2\le a^2\sum_k\omega_k^2\exp(-2\beta\omega_k),\qquad\lVert\chi''(s)\rVert^2\le a^2\sum_k\omega_k^4\exp(-2\beta\omega_k).$$

The sum of a function with one maximum over a grid of the spacing $\frac{2\pi}S$ is at most $\frac S{2\pi}$ times its integral plus its maximum. As $S\ge1\ge\beta$, the two sums are at most

$$\frac S{\beta^3}\Bigl(\frac1{8\pi}+\exp(-2)\Bigr)\le0.18\,\frac S{\beta^3},\qquad\frac S{\beta^5}\Bigl(\frac3{8\pi}+16\exp(-4)\Bigr)\le0.42\,\frac S{\beta^5}.$$

This gives $\lVert\chi'\rVert\le0.32\,\beta^2$ and $\lVert\chi''\rVert\le0.49\,\beta$. A point with a distance below one from the path has $\lvert\operatorname{Im}s\rvert<1$, and $\lVert(\xi,\zeta)-\chi(s)\rVert\le1+0.32\,\beta^2$. So by (8)

$$\lVert v\rVert\le\sigma\bigl(1+0.49\,\beta\,(1+0.32\,\beta^2)+0.32\,\beta^2\bigr)\le\sigma(1+\beta)=1 .$$

*The dimension.* Up to the time $T$ the clock runs through one full period of $\chi$. Over this period the coordinates of $\chi$ have the mean zero, are uncorrelated, and have the variances $\frac12a_k^2$, two for each $k$. We may leave out the coordinate $s$, because a projection does not increase distances or dimensions. As $s=\sigma t$, a mean over the time is a mean over the period. So the mean square distance of the points of the path from an affine subspace of a dimension of at most $2j$ is at least the sum of all but the $2j$ largest of these variances, which is $\sum_{k=j+1}^qa_k^2$. If it is larger than $\varepsilon^2$, some point of the path is farther than $\varepsilon$ from the subspace. For $q=\infty$ this sum is

$$\frac{a^2\exp(-2(1+\beta)\omega_{j+1})}{1-\exp(-4\pi(1+\beta)/S)}\ge\frac{a^2S}{4\pi(1+\beta)}\exp(-2(1+\beta)\omega_{j+1})\ge\frac{9\beta^7}{128\pi}\exp(-2(1+\beta)\omega_{j+1}).$$

The time has cancelled. If $q\ge j+\frac T5$, the terms after $q$ are at most the part $\exp(-\frac{4\pi}5)<0.09$ of this sum, and more than $0.14^2\,\beta^7\exp(-2(1+\beta)\omega_{j+1})$ is left. So the dimension is at least $2j+1$ if

$$\varepsilon\le0.14\,\beta^{7/2}\exp(-(1+\beta)\,\omega_{j+1}),\qquad\text{that is}\qquad j+1\le\frac T{2\pi(1+\beta)^2}\log\frac{0.14\,\beta^{7/2}}\varepsilon .$$

The largest such $j\ge0$ gives (2). If there is none, (2) is negative.

*A loss that is not negative.* The loss (7) is not bounded below. Let $B_0$ be the largest norm of a point of the path up to the time $T$, let $z$ be the vector of all weights and $z\cdot z$ the sum of their squares, and add $\bigl(\frac{z\cdot z}{(B_0+3)^2}\bigr)^\nu$ with an integer $\nu$ to the loss. At complex points with a distance below $2$ from the path $\lvert z\cdot z\rvert\le(B_0+2)^2$, so the gradient of the new term is at most $2\nu\,\frac{(B_0+2)^{2\nu-1}}{(B_0+3)^{2\nu}}$ there. This goes to zero for $\nu\to\infty$. So the path up to the time $T$ changes as little as we like. The bound on $\lVert v\rVert$ is strict, because $0.49\cdot1.32+0.32<1$. The bound on the mean square distance is strict too, because more than $0.14^2\,\beta^7\exp(-2(1+\beta)\omega_{j+1})$ is left. So both hold for the new loss if $\nu$ is large. As (7) grows at most linearly, the new loss is bounded below, and we add a constant to it.

*The limit.* The lower bound in (3) is (2) with a $\beta$ that goes to zero so slowly that $\log\frac1\beta=o(\log\frac\delta\varepsilon)$. For the upper bound put $N=\log\frac\delta\varepsilon$ and cut $[0,T]$ into $\lceil\frac T{N\varrho}\rceil$ pieces of a length of at most $N\varrho$. By (1) the pieces have together at most the dimension

$$\Bigl(\frac T{\pi\varrho}+0.38\Bigl\lceil\frac T{N\varrho}\Bigr\rceil\Bigr)\bigl(N+\log(N+2)\bigr)+\Bigl\lceil\frac T{N\varrho}\Bigr\rceil .$$

The smallest affine subspace that contains all of theirs has at most the sum of the dimensions plus the number of the pieces less one. As $N\to\infty$ and $\frac T\varrho\to\infty$, the first term is $(\frac1\pi+o(1))\frac T\varrho N$ and all others are smaller. The proof of (1) uses no gradient, so all this holds for every training rule.

**Part 2.** The rule is $\dot w_i=w_i(1-w_i^2)$. With $F(z)=(1+\exp(2z))^{-1/2}$ the solutions in $(0,1)$ are $w_i(t)=F(\tau_i-t)$, where the number $\tau_i$ is any real number. A point with a distance below $\frac12$ from the path has $\lvert w_i\rvert<\frac32$, so $\lvert w_i(1-w_i^2)\rvert\le\frac32(1+\frac94)<5$.

*Upper bound.* Let $0<\alpha<\frac\pi4$. In the strip $\lvert\operatorname{Im}z\rvert<\frac\pi2-\alpha$ the function $F(\tau_i-z)$ is holomorphic. There the number $\exp(2(\tau_i-z))$ has an angle of at least $2\alpha$ with the negative real axis, so its distance from $-1$ is at least $\sin2\alpha$, and $\lvert F(\tau_i-z)\rvert\le(\sin2\alpha)^{-1/2}$. The map $z\mapsto\exp\bigl(\frac{\pi z}{\pi-2\alpha}\bigr)$ takes the strip to the right half plane. So in the strip $[0,T]$ has the hyperbolic length $\frac{\pi T}{\pi-2\alpha}$. Part 1 of the theorem on analytic networks bounds the dimension by

$$\Bigl\lceil\frac2{\pi^2}\Bigl(\frac{\pi T}{\pi-2\alpha}+\log4\Bigr)\log\frac2{\varepsilon\sqrt{\sin2\alpha}}\Bigr\rceil .$$

Let $\alpha$ go to zero slowly.

*Lower bound.* Let $h>0$, $N=\lfloor\frac Th\rfloor\ge1$, $\nu=\frac{\pi^2}{2h}+\frac12\log N$ and $0<\alpha<1$. We show: *if $\varepsilon^2\exp(\frac{\pi^2}h)(T+2\nu)\le\alpha$, then the dimension is at least $(1-\alpha)N$ for every grid of numbers $\tau_i$ on $[-\nu,T+\nu]$ with a small enough spacing $\eta_\circ$.*

Let $\Delta(z)=F(z-h)-F(z)>0$. The $N$ vectors $w(jh+h)-w(jh)$, $0\le j<N$, are the rows of the matrix $V$ with the entries $\Delta(\tau_i-jh)$. If an affine subspace of dimension $D$ is within $\varepsilon$ of the path, then $V$ differs in each entry by at most $2\varepsilon$ from a matrix whose rank is at most $D$. So the sum of all but the $D$ largest eigenvalues of $VV^\top$ is at most $4\varepsilon^2Np$. Multiply this by $\eta_\circ$ and let $\eta_\circ$ go to zero. Then $\eta_\circ p$ goes to $T+2\nu$, and $\eta_\circ VV^\top$ goes to the matrix of the inner products of the functions $\Delta(\cdot-jh)$ on $[-\nu,T+\nu]$.

On the whole real line this is a Toeplitz matrix. Its eigenvalues are at least the minimum over $\lvert\vartheta\rvert\le\pi$ of its symbol $\frac1h\sum_{k\in\mathbb{Z}}\bigl\lvert\hat\Delta\bigl(\frac{\vartheta+2\pi k}h\bigr)\bigr\rvert^2$, where $\hat\Delta(\omega)=\int\Delta(z)\exp(-\mathrm{i}\omega z)\,\mathrm{d}z$. With $r=\exp(2z)$

$$\int_{-\infty}^\infty-F'(z)\,\exp(-\mathrm{i}\omega z)\,\mathrm{d}z=\frac12\int_0^\infty\frac{r^{-\mathrm{i}\omega/2}}{(1+r)^{3/2}}\,\mathrm{d}r=\frac{\Gamma\bigl(1-\frac{\mathrm{i}\omega}2\bigr)\Gamma\bigl(\frac12+\frac{\mathrm{i}\omega}2\bigr)}{2\,\Gamma(\frac32)},$$

and the square of its absolute value is $\frac{\pi\omega}{\sinh\pi\omega}$. So $\lvert\hat\Delta(\omega)\rvert^2=\frac{4\sin^2(\omega h/2)}{\omega^2}\cdot\frac{\pi\omega}{\sinh\pi\omega}$. For $\lvert\vartheta\rvert\le\pi$ the term with $k=0$ alone is at least

$$\frac1h\cdot\frac{4h^2}{\pi^2}\cdot\frac{\pi^2/h}{\sinh(\pi^2/h)}\ge8\exp\Bigl(-\frac{\pi^2}h\Bigr).$$

The parts of the functions outside $[-\nu,T+\nu]$ change the eigenvalues by at most the sum of their squared norms. Because $\Delta(z)\le\exp(h-z)$ and $\Delta(z)\le\frac12\exp(2z)$, this sum is at most $N\bigl(\frac12\exp(-2\nu)+\frac1{16}\exp(-4\nu)\bigr)\le N\exp(-2\nu)=\exp(-\frac{\pi^2}h)$. So in the limit all $N$ eigenvalues are at least $7\exp(-\frac{\pi^2}h)$, and

$$(N-D)\cdot7\exp\Bigl(-\frac{\pi^2}h\Bigr)\le4\varepsilon^2N\,(T+2\nu).$$

Hence $N-D\le\frac47\alpha N$ in the limit, and less than $\alpha N$ for a small spacing.

For (4) take $h=\frac{\pi^2}{2(1-\alpha)}\bigl(\log\frac1\varepsilon\bigr)^{-1}$. Then $\varepsilon^2\exp(\frac{\pi^2}h)=\varepsilon^{2\alpha}$, and $T+2\nu$ is at most a constant times $T+\log\frac1\varepsilon+\log\frac Th$. As $\log T=o(\log\frac1\varepsilon)$, the condition holds for every fixed $\alpha$ if $\varepsilon$ is small, and $(1-\alpha)N$ is $(1-\alpha)^2\,\frac2{\pi^2}\,T\log\frac1\varepsilon$ up to rounding.

**Part 3.** Let $H=A^\top A$, the Hessian of the objective $\frac12\lVert A\theta-y\rVert^2$, and $r=\theta_0-\theta_\infty$, a vector in the range of $H$. Then $\theta_t=\theta_\infty+\exp(-tH)\,r$.

*Upper bound.* Formula (6) of [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss|the page on lazy training]] with the function $z\mapsto\exp(-zt)$, which is bounded by one, and the rates $\nu_1,\ldots,\nu_q$ of that page for the interval of the positive eigenvalues give functions $\alpha_j$ with $\bigl\lvert\exp(-\mu t)-\sum_j\alpha_j(\mu)\exp(-\nu_jt)\bigr\rvert\le2\exp\bigl(-\frac{\pi^2q}{2\log(4\kappa)}\bigr)$ for each of these eigenvalues $\mu$ and all $t\ge0$. So the path is within $2r_0\exp\bigl(-\frac{\pi^2q}{2\log(4\kappa)}\bigr)$ of $\theta_\infty$ plus the span of the vectors $\alpha_j(H)\,r$. This is the first bound.

For the second, let $0\le t'<t$ and $U=\exp(-(t-t')H)$. For $z=\theta_{t'}-\theta_\infty$ we have $\lVert z-Uz\rVert^2\le\lVert z\rVert^2-\lVert Uz\rVert^2$, because $(1-c)^2\le1-c^2$ for $0\le c\le1$. Cut the interval $(0,r_0^2]$ into $\lceil\frac{r_0^2}{2\varepsilon^2}\rceil$ intervals of a length of at most $2\varepsilon^2$, and take from each the point of the path whose squared distance from $\theta_\infty$ is in its middle. Each point of the path is within $\varepsilon$ of one of them, and so many points lie in an affine subspace of a dimension that is smaller by one.

*Lower bound.* Let $\mu_i$ be $N$ of the positive eigenvalues of $H$, each at least $\exp(h)$ times the next, and let $r_i$ be the components of $r$ in their eigenvectors. $H$ may have other eigenvalues. We show: *if $Q\,\varepsilon\,\bigl(\sum_ir_i^{-2}\bigr)^{1/2}<1$ with $Q=\mathrm{e}\sqrt{2N}\exp\bigl(\frac{\pi^2}{2h}\bigr)$, then the dimension is at least $N-1$.* A projection does not increase distances, so we may look at the $N$ components only. If the dimension is at most $N-2$, then the affine subspace and $\theta_\infty$ lie in an affine subspace of dimension at most $N-1$. So there is a unit vector $c\in\mathbb{R}^N$ with $\lvert\sum_ic_ir_i\exp(-\mu_it)\rvert\le\varepsilon$ for all $t\ge0$. By Step 1 of the proof of part 2 of the page on lazy training $\lvert c_ir_i\rvert\le Q\varepsilon$ for all $i$. So $1=\sum_ic_i^2\le Q^2\varepsilon^2\sum_ir_i^{-2}<1$, which is wrong.

Now let $h=\frac{\pi^2}2\bigl(\log\frac{r_0}{4N_0^{3/2}\varepsilon}\bigr)^{-1}$, $N=\lfloor\frac{\log\kappa}h\rfloor+1\le N_0$, $\mu_i=\exp(-ih)$ for $0\le i<N$, and $r_i=r_0/\sqrt N$. If needed, add the eigenvalue $\frac1\kappa$ with the component zero. Then $\bigl(\sum_ir_i^{-2}\bigr)^{1/2}=\frac N{r_0}$, and the condition is $\mathrm{e}\sqrt2\,N^{3/2}\,\frac{r_0}{4N_0^{3/2}\varepsilon}\cdot\frac\varepsilon{r_0}<1$, which holds because $\mathrm{e}\sqrt2<4$. So the dimension is at least $\lfloor\frac{\log\kappa}h\rfloor$, and this is (6). $\square$

> [!notation]
> - $s$ — a weight that runs like a clock. $\sigma$ is its speed and $S$ the way that it goes.
> - $\omega_k$ — the frequencies of the curve. In part 2 $\omega$ is the variable of the Fourier transform.
> - $a_k$ — the radii of its circles. $a$ is a common factor.
> - $E$ — the squared speed of the curve.
> - $q$ — the number of circles, or in part 3 the number of rates.
> - $\xi_k$, $\zeta_k$ — the other weights of the example in part 1.
> - $\chi$ — the curve that they run along.
> - $\operatorname{Im}$ — the imaginary part of a complex number.
> - $F$ — the path of one weight of the diagonal network.
> - $z$ — a complex number. In parts 1 and 3 it is also a vector of weights.
> - $B_0$ — a bound on the weights along the path.
> - $\tau_i$ — the time at which the weight $w_i$ grows.
> - $\alpha$ — a small number. $\alpha_j$ are functions of an eigenvalue.
> - $h$ — a distance of times, or of eigenvalues on the logarithmic scale.
> - $N$ — the number of digits $\log(\delta/\varepsilon)$ in part 1, and later the number of differences or of eigenvalues.
> - $\nu$ — the length by which the grid is longer than the training time on each side. $\nu_j$ are the rates in part 3. In part 1 $\nu$ is a large exponent.
> - $\eta_\circ$ — the spacing of the grid.
> - $\Delta$ — the change of $F$ over the distance $h$. $\hat\Delta$ is its Fourier transform.
> - $V$ — the matrix of these changes.
> - $D$ — the dimension of a subspace.
> - $\vartheta$ — an angle.
> - $\Gamma$ — the gamma function.
> - $\mu$ — a positive eigenvalue of $H$. $\mu_i$ are the eigenvalues in the example.
> - $c$ — a unit vector that is orthogonal to a subspace.
> - $\mathbb{Z}$ — the integers.
> - $r$ — the start minus the limit in part 3, with the components $r_i$. In part 2 it is a variable of integration.
> - $U$ — the matrix that moves a point of the path to a later time.
> - $Q$ — a bound on the coefficients of a small combination of exponentials.

## Remarks

- **What it means.** Among all paths of gradient flow with the same $\delta$ and $G$, the largest dimension is about $\frac1\pi$ times the product of two numbers: the time in units of the radius of convergence and the number of digits. This holds if both numbers are large. A single path can have a much smaller dimension. The path for a linear loss is a straight line. A bound that is smaller than (3) by a fixed factor in this limit has to use more than $\delta$, $G$, $T$ and $\varepsilon$.
- **Why the network in part 2 needs so many.** Its weights grow one after the other, each in a time of the order one. So the path is a front that moves through the coordinates, and at each time it moves in a new direction. The theorem on analytic networks allows this. It says only that a time as long as the radius of convergence adds on average at most about $\frac1\pi\log\frac1\varepsilon$ dimensions.
- **The loss in part 1** is not the loss of a network on data. Up to the time $T$ it falls in proportion to the time. At a fixed accuracy this is necessary. The path has at most the length $\sqrt{T\,(\mathcal{L}(\theta_0)-\mathcal{L}(\theta_T))}$ in the Euclidean norm, and so its dimension is at most this length divided by $2\varepsilon$. If $\varepsilon$ goes to zero as in (3), this argument does not exclude a smaller fall.
- **In the experiment** on this page the equations (8) are solved from the start up to the time $60$. With $\delta=G=1$, $\beta=0.5$ and $100$ circles, $83$ dimensions are enough at six digits for $3001$ computed points of the path, and the bounds are $77$ and $350$. This tests (2) for this $\beta$ and not the constant in (3), which needs a small $\beta$ and many more digits. The diagonal network with a grid of starts needs at the accuracy $10^{-4}$ at least $27$, $51$ and $98$ dimensions up to the times $20$, $40$ and $80$.

## What is known

- **The factor $\frac1\pi$ for bounded holomorphic functions is classical.** The entropy per unit length of the functions that are bounded in the strip $\lvert\operatorname{Im}z\rvert<\varrho$ is $\frac1{\pi\varrho}(\log\frac1\varepsilon)^2$ to first order. [[collet1999extensive]] quote this from Kolmogorov and Tikhomirov (Theorem 4.1). For compact sets in one variable the limits of entropy and of widths are given by a capacity ([[bandtlow2021new]], Section 1.1, and [[prokhorov2009ratios]], where the credits are). What we add is that single paths of gradient flow with a bounded velocity reach this factor.
- **Curves as paths of training.** Every smooth embedded compact arc is a path of gradient flow on some smooth loss ([[tao2026when]], Lemma 2.3 with the identity as the map). The loss (7) is analytic with explicit constants. For translates of a periodic function the mean square distance from the best subspace is a sum of squared Fourier coefficients ([[arbes2025kolmogorov]], Lemmas 3.2 and 4.3). The proof of part 1 uses the same fact.
- **Fronts.** For a jump that moves with constant speed the distance from the best subspace of the dimension $N$ falls no faster than $N^{-1/2}$ in order ([[ohlberger2016reduced]], Section 5.1). The front in part 2 is smooth, so the dimension grows only with the number of digits.
- **Least squares.** The rate in the first number of (5) is that of a rational Krylov method of Druskin, Knizhnerman and Zaslavsky, as described in [[guttel2010rational]] (Section 7.6.2). It uses one subspace for all times. The length of these paths is at most a number of the order $r_0\sqrt{\log\kappa}$, and this order is reached ([[gupta2021path]], Theorems 10 and 18).
- We found no earlier lower bound on the dimension of a path of training. The search covered approximation theory, the reduction of models and machine learning, and it can have missed something.
