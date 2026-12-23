---
type: result
summary: "In the lazy regime about log condition number times log accuracy many numbers predict the loss curve, for the worst spectrum no continuous summary can do with fewer, and accuracy relative to the current loss needs one per eigenvalue."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: numbers-that-predict-the-loss
assumes: ["[[Gradient flow (definition)]]", "[[Linearized network (definition)]]", "[[Kernel regression with a fixed kernel]]", "[[Squared loss]]"]
uses: ["[[Predictive summary of training]]"]
independent-of: [data, target, regime]
about: ["[[Closure of training on a small state]]", "[[Lazy training]]", "[[Neural tangent kernel]]"]
review: draft
---

In [[Lazy training|the lazy regime]] the predictions are linear in the parameters, as for a [[Linearized network (definition)|linearized network]], and gradient flow on the [[Squared loss|squared loss]] moves the vector $u_t\in\mathbb{R}^n$ of the residuals on the $n$ examples by $\dot u_t=-\frac1nKu_t$, with [[Kernel regression with a fixed kernel|a fixed kernel matrix $K$]]. Let $\mu_i$ be the eigenvalues of $\frac1nK$ and $v_i$ its orthonormal eigenvectors. The loss is

$$\mathcal{L}(t)=\frac1{2n}\lVert u_t\rVert^2=\sum_{i=1}^nc_i\,\mathrm{e}^{-2\mu_it},\qquad c_i=\frac{(v_i^\top u_0)^2}{2n}.\tag{1}$$

A [[Predictive summary of training|predictive summary]] is a continuous map $\psi$ from the residuals with $\mathcal{L}(0)\le1$ to $\mathbb{R}^q$. It may depend on $K$ in any way. Its accuracy $\varepsilon\in(0,1)$ is the largest error of the predicted loss over all times $t\ge0$ and all these residuals. So $\varepsilon$ is relative to the scale of the loss at the start.

**1. Few numbers are enough.** Let all eigenvalues lie in $[\mu_{\min},\mu_{\max}]$ with $\mu_{\min}>0$, and $\Gamma=\mu_{\max}/\mu_{\min}$. There is a summary with accuracy $\varepsilon$ and

$$q=\Bigl\lceil\frac2{\pi^2}\,\log(4\Gamma)\,\log\frac2\varepsilon\Bigr\rceil .\tag{2}$$

It predicts $\mathcal{L}(t)\approx\sum_{j=1}^q\psi_j\,\mathrm{e}^{-2\nu_jt}$ with rates $\nu_j$ that depend only on $\mu_{\min}$, $\mu_{\max}$ and $q$. The $\psi_j$ are quadratic forms in $u_0$.

If the prediction is needed only up to a time $T$, the eigenvalues may go down to zero, and it is enough to take

$$q=\Bigl\lceil\frac2{\pi^2}\,\log(4+8\mu_{\max}T)\,\log\frac{2\mathrm{e}}\varepsilon\Bigr\rceil .\tag{3}$$

**2. Fewer are not.** Let $h>0$, and let $N$ be the size of the largest set of positive eigenvalues in which each is at least $\mathrm{e}^h$ times the next smaller one. If

$$2\mathrm{e}\,N\sqrt{2N}\;\mathrm{e}^{\pi^2/(2h)}\,\varepsilon<1,\tag{4}$$

then every summary with accuracy $\varepsilon$ has $q\ge N$. So the least number that is enough for every kernel matrix with the condition number $\Gamma$ is

$$\Bigl(\frac2{\pi^2}+o(1)\Bigr)\log\Gamma\;\log\frac1\varepsilon\tag{5}$$

if $\varepsilon\to0$, $\Gamma\to\infty$ and $\log\log\Gamma=o(\log\frac1\varepsilon)$. For the single kernel matrix with the eigenvalues $\mu_i=i^{-\alpha}$, $i\le n$, it is (5) with $\log\Gamma=\alpha\log n$, if $\varepsilon\to0$ and $n\to\infty$ with $\log\log\frac1\varepsilon=o(\log n)$ and $\log\log n=o(\log\frac1\varepsilon)$, for each fixed $\alpha>0$.

**3. A bound without the kernel.** For every kernel matrix there is a summary with accuracy $\varepsilon$ and $\lceil\frac1\varepsilon\rceil+1$ numbers. It is not linear in the $c_i$. So the last condition for (5) cannot be dropped.

**4. Relative to the current loss all numbers are needed.** Let the eigenvalues be distinct and positive, and let the prediction $\hat{\mathcal{L}}(t)$ have to satisfy $\lvert\hat{\mathcal{L}}(t)-\mathcal{L}(t)\rvert\le\varepsilon\,\mathcal{L}(t)$ at all times, for a fixed $\varepsilon<1$. Then $q\ge n$.

```figure
id: numbers-that-predict-lazy-training
title: How many numbers predict the loss curve in the lazy regime
about: The bound (3) of the theorem without rounding, 2/π² · ln(4 + 8μT) · ln(2e/ε), over the number of correct digits of the predicted loss, −log₁₀ ε. The largest eigenvalue times the training time, μT, is 10³, 10⁶ and 10⁹. The grey curve is the bound of part 3, 1/ε + 1, which holds for every kernel and every time. Fewer than the smaller of the two are always enough.
x: correct digits of the predicted loss | 0.3 .. 4
y: numbers that are enough | 0 .. 70
series: *μT* = 10³ | 2 / pi^2 * ln(4 + 8 * 1000) * (ln(2) + 1 + x * ln(10))
series: *μT* = 10⁶ | 2 / pi^2 * ln(4 + 8 * 1000000) * (ln(2) + 1 + x * ln(10))
series: *μT* = 10⁹ | 2 / pi^2 * ln(4 + 8 * 1000000000) * (ln(2) + 1 + x * ln(10))
series: any kernel | 10^x + 1 | grey
```

> [!notation]
> - $u_t$ — the residuals on the training examples at the time $t$.
> - $\mu_i$ — the eigenvalues of the kernel matrix divided by $n$. $\mu_{\min}$ and $\mu_{\max}$ are bounds on them.
> - $v_i$ — the orthonormal eigenvectors.
> - $c_i$ — the share of the loss at the start that decays at the rate $2\mu_i$.
> - $\psi$ — the summary, and $\psi_j$ its numbers.
> - $q$ — how many numbers it has.
> - $\varepsilon$ — the accuracy.
> - $\Gamma$ — the ratio of the largest and the smallest eigenvalue.
> - $\nu_j$ — the rates that the prediction uses.
> - $T$ — the time up to which a prediction is needed.
> - $h$ — a distance between eigenvalues on the logarithmic scale.
> - $N$ — the number of eigenvalues at such distances.
> - $\alpha$ — the exponent of a power law.
> - $\hat{\mathcal{L}}$ — the predicted loss.

## Proof

**Part 1.** Let $0<\nu_1<\ldots<\nu_q$ and $P(z)=\prod_{j=1}^q\frac{z-\nu_j}{z+\nu_j}$. Let $g$ be bounded by $G_0$ in absolute value and analytic on the half plane of the $z$ with real part at least zero. *Then for $\mu>0$*

$$\Bigl\lvert g(\mu)-\sum_{j=1}^qa_j(\mu)\,g(\nu_j)\Bigr\rvert\le G_0\lvert P(\mu)\rvert,\qquad a_j(\mu)=\frac{2\mu\,P(\mu)}{(\mu^2-\nu_j^2)\,P'(\nu_j)},\tag{6}$$

with the limit one for $a_j(\nu_j)$. To see it, integrate $g(z)\,\frac{P(\mu)}{P(z)}\,\frac{2\mu}{(z-\mu)(z+\mu)}$ along the imaginary axis and close the path by a large half circle on the right, on which the integrand is of the order $\lvert z\rvert^{-2}$. The residues at $\mu$ and at the $\nu_j$ add up to the difference in (6). On the imaginary axis $\lvert P\rvert=1$, and $\frac1{2\pi}\int_{-\infty}^\infty\frac{2\mu}{\mu^2+\tau^2}\,\mathrm{d}\tau=1$.

Take $g(z)=\mathrm{e}^{-2zt}$, which is bounded by one. Sum (6) over the eigenvalues with the weights $c_i$, whose sum is at most one. With $\psi_j=\sum_ic_ia_j(\mu_i)=\frac1{2n}u_0^\top a_j(\tfrac1nK)\,u_0$ the prediction in the theorem has an error of at most $\max_i\lvert P(\mu_i)\rvert$, at all times.

It remains to choose the rates. If $\Gamma=1$, take $\nu_1=\mu_{\min}$ and any others, and the error is zero. Let $\Gamma>1$. Zolotarev's problem for the intervals $[-\mu_{\max},-\mu_{\min}]$ and $[\mu_{\min},\mu_{\max}]$ has a solution $P_\circ$, a quotient of two polynomials of degree at most $q$ with $P_\circ(-z)=1/P_\circ(z)$, whose absolute value on the first interval is less than $2\exp\bigl(-\frac{\pi^2q}{2\log(4\Gamma)}\bigr)$ (Corollary 3.2 and Theorem 3.3 of [[beckermann2017singular]]). So up to a sign $P_\circ(-z)$ is a product of at most $q$ factors $\frac{z-\omega}{z+\omega}$. For $\mu\in[\mu_{\min},\mu_{\max}]$ the absolute value of a factor does not grow if a complex $\omega=\omega_1+\mathrm{i}\,\omega_2$ is replaced by $\lvert\omega\rvert$, because

$$\Bigl\lvert\frac{\mu-\omega}{\mu+\omega}\Bigr\rvert^2=\frac{\mu^2+\lvert\omega\rvert^2-2\mu\omega_1}{\mu^2+\lvert\omega\rvert^2+2\mu\omega_1},$$

nor if then a number $\omega$ outside $[\mu_{\min},\mu_{\max}]$ is replaced by the nearer end of the interval. More factors make the product smaller. So there are $q$ rates $\nu_j$ in the interval with $\lvert P\rvert$ below the same bound, and we can make them different by a small change, because the inequality is strict. With (2) the bound is at most $\varepsilon$.

For a prediction up to the time $T$, use the variable $z+\frac1{2T}$. For $0\le t\le T$ the function $\mathrm{e}^{-2zt}$ is at most $\mathrm{e}$ in absolute value where the real part of $z$ is at least $-\frac1{2T}$. The shifted eigenvalues lie in $[\frac1{2T},\mu_{\max}+\frac1{2T}]$, with the ratio $1+2\mu_{\max}T$. This gives (3), with the rates $\nu_j-\frac1{2T}$ in the prediction.

**Part 2.** Choose $N$ eigenvalues as in the statement, and call them $\mu_1,\ldots,\mu_N$ from now on. We use only residuals in the span of their eigenvectors.

*Step 1. If $\lvert g(t)\rvert\le G_0$ for all $t\ge0$ and $g(t)=\sum_{i=1}^Nr_i\mathrm{e}^{-2\mu_it}$, then $\lvert r_i\rvert\le QG_0$ for all $i$ with $Q=\mathrm{e}\sqrt{2N}\,\mathrm{e}^{\pi^2/(2h)}$.* Fix $i$. Let $\sigma_0=\mu_i/N$ and $\zeta_j=2\mu_j+\sigma_0$. The function $g(t)\,\mathrm{e}^{-\sigma_0t}=\sum_jr_j\mathrm{e}^{-\zeta_jt}$ has a norm of at most $G_0(2\sigma_0)^{-1/2}$ in $L_2(0,\infty)$. This norm is at least $\lvert r_i\rvert$ times the distance of $\mathrm{e}^{-\zeta_it}$ from the span of the other exponentials. By Cauchy's formula for the determinant of the matrix with the entries $\frac1{\zeta_j+\zeta_k}$, this distance is $(2\zeta_i)^{-1/2}\prod_{j\ne i}\frac{\lvert\zeta_i-\zeta_j\rvert}{\zeta_i+\zeta_j}$. So

$$\lvert r_i\rvert\le G_0\sqrt{\frac{\zeta_i}{\sigma_0}}\prod_{j\ne i}\frac{\zeta_i+\zeta_j}{\lvert\zeta_i-\zeta_j\rvert}\le G_0\sqrt{2N+1}\,\prod_{j\ne i}\Bigl(1+\frac1N\Bigr)\frac{\mu_i+\mu_j}{\lvert\mu_i-\mu_j\rvert}.$$

The factors $1+\frac1N$ and the root are together at most $\mathrm{e}\sqrt{2N}$, because $(1+\frac1N)^{N-1}\sqrt{1+\frac1{2N}}\le\mathrm{e}$. With $\tau_{ij}=\lvert\log\frac{\mu_i}{\mu_j}\rvert$ the last fraction is $\coth\frac{\tau_{ij}}2$. The numbers $\tau_{ij}$ on each side of $\mu_i$ are at least $h,2h,3h,\ldots$ and $\log\coth$ decreases, so the logarithm of the product is at most

$$2\sum_{k\ge1}\log\coth\frac{kh}2\le\frac2h\int_0^\infty\log\coth\frac\tau2\,\mathrm{d}\tau=\frac2h\cdot\frac{\pi^2}4 .$$

*Step 2.* Suppose that $q\le N-1$. We may add constant numbers to the summary, so let $q=N-1$. Let $G_0=\frac1{2NQ}$, which is larger than $\varepsilon$ by (4). The points $r\in\mathbb{R}^N$ with $\sup_{t\ge0}\lvert\sum_ir_i\mathrm{e}^{-2\mu_it}\rvert=G_0$ are the unit sphere of a norm, up to a factor. On it $\lvert r_i\rvert\le\frac1{2N}$ by Step 1. So $c_i=\frac1{2N}+r_i\ge0$ and $\sum_ic_i\le1$. The residuals $\sum_i\sqrt{2nc_i}\,v_i$ depend continuously on $r$ and have these weights. So the summary is a continuous map from this sphere, which has the dimension $N-1$, to $\mathbb{R}^{N-1}$. By the theorem of Borsuk and Ulam it takes the same value at some $r$ and $-r$. (This is the argument of Theorem 3.1 of [[devore1989optimal]], for a ball that is moved into the set of possible weights.) The prediction is then the same, but the two loss curves differ by $2\sum_ir_i\mathrm{e}^{-2\mu_it}$, whose largest size is $2G_0>2\varepsilon$. So the prediction is wrong by more than $\varepsilon$ for one of them.

*Step 3, the consequences.* Let $\Gamma$ and $\varepsilon$ be given. The upper bound in (5) is (2). For the lower bound take $h=\frac{\pi^2}2\bigl((1-\delta)\log\frac1\varepsilon\bigr)^{-1}$ for a fixed $\delta>0$ and the matrix with the $N=\lfloor\frac{\log\Gamma}h\rfloor+1$ eigenvalues $\mathrm{e}^{-ih}$, $0\le i<N$ (and one at $\frac1\Gamma$, if the last is larger). The left side of (4) is at most $C N^{3/2}\varepsilon^{\delta}$. It tends to zero, because $\log N=O(\log\log\Gamma+\log\log\frac1\varepsilon)=o(\log\frac1\varepsilon)$. So $q\ge N\ge(1-\delta)\frac2{\pi^2}\log\Gamma\log\frac1\varepsilon$, for every $\delta$.

For $\mu_i=i^{-\alpha}$ choose the indices $i_1=1$ and $i_{k+1}=\lceil i_k\mathrm{e}^{h/\alpha}\rceil$ as long as they are at most $n$. Then $\log i_{k+1}\le\log i_k+\frac h\alpha+\frac1{i_k}$. As $i_k\ge\max(k,\mathrm{e}^{(k-1)h/\alpha})$, the sum of the $\frac1{i_k}$ is at most $C(1+\log(1+\frac\alpha h))$ (use the first bound for $k\le(1+\frac\alpha h)^2$ and the second after that). So $N\ge\frac\alpha h\bigl(\log n-C(1+\log(1+\frac\alpha h))\bigr)$. With the same $h$ the subtracted term is of the order $\log\log\frac1\varepsilon=o(\log n)$. The upper bound is (2) with $\Gamma=n^\alpha$.

**Part 3.** Let $J=\lceil\frac1\varepsilon\rceil$, $m_0=\sum_ic_i\le1$ and $\mu_{\max}$ the largest eigenvalue. Let $Y:[0,1]\to\mathbb{R}$ be the function that takes the values $\mu_i$ in increasing order, each on an interval of length $c_i$, and the value $\mu_{\max}$ after $m_0$. Then

$$\mathcal{L}(t)=\int_0^1\mathrm{e}^{-2tY(\tau)}\,\mathrm{d}\tau-(1-m_0)\,\mathrm{e}^{-2\mu_{\max}t}.$$

The summary consists of $m_0$ and of the means $Y_j$ of $Y$ over the intervals $[\frac{j-1}J,\frac jJ]$, $j=1,\ldots,J$. It is continuous in the $c_i$, because a change of the $c_i$ changes $Y$ in $L_1$ by at most $\mu_{\max}$ times the sum of the changes. The prediction replaces the integral by $\frac1J\sum_j\mathrm{e}^{-2tY_j}$. On each interval $Y$ and $Y_j$ lie between the smallest and the largest value of $Y$ there, so the error on it is at most $\frac1J$ times the difference of $\mathrm{e}^{-2tY}$ at these two values. $Y$ does not decrease, so these differences add up to at most one. The error is at most $\frac1J\le\varepsilon$.

**Part 4.** Let $\mu_1<\ldots<\mu_n$. For $A,M>0$ and $r\in[-A,A]^n$ take $c_i=\exp(r_i-M(\mu_n-\mu_i)^2-a_0)$, with $a_0$ so large that $\sum_ic_i\le1$. At the time $t_i=M(\mu_n-\mu_i)$ the logarithm of the term $i$ of the loss minus that of the term $j$ is $r_i-r_j+M(\mu_i-\mu_j)^2$. So for $M\to\infty$ the term $i$ is all of the loss at this time, up to a factor $1+o(1)$, uniformly in $r$. Suppose that $q\le n-1$. The boundary of the cube $[-A,A]^n$ is a sphere of dimension $n-1$, and the residuals $\sum_i\sqrt{2nc_i}\,v_i$ depend continuously on $r$. So by the theorem of Borsuk and Ulam there is an $r$ with some $\lvert r_i\rvert=A$, such that the summary is the same for $r$ and $-r$. At the time $t_i$ the two losses differ by the factor $\mathrm{e}^{2A}(1+o(1))$. One prediction can be right for both only if this factor is at most $\frac{1+\varepsilon}{1-\varepsilon}$. For large $A$ it is larger. $\square$

> [!notation]
> - $g$ — a function that is approximated, or a combination of exponentials.
> - $G_0$ — a bound on it.
> - $P$ — a product with the zeros $\nu_j$ whose absolute value is one on the imaginary axis. $P_\circ$ is the solution of Zolotarev's problem.
> - $z$ — a complex variable.
> - $a_j$ — the weight function of the rate $\nu_j$.
> - $\omega$ — a zero of a product of this kind. $\omega_1$ and $\omega_2$ are its real and imaginary parts.
> - $r$ — a vector of coefficients.
> - $Q$ — a bound on the coefficients of a bounded combination of exponentials. $Q_i$ is the largest value of coefficient $i$ if the combination is bounded by one.
> - $\sigma_0$ — a small shift of the exponents.
> - $\zeta_j$ — the shifted exponents.
> - $J$ — the number of means.
> - $\tau_{ij}$ — a distance of two eigenvalues on the logarithmic scale. $\tau$ is a variable of integration.
> - $\delta$ — a small number.
> - $C$ — a constant.
> - $m_0$ — the loss at the start.
> - $Y$ — the eigenvalues in increasing order, each for a share $c_i$. $Y_j$ are its means over intervals of the same length.
> - $A$ — a large number.
> - $M$ — another one.
> - $a_0$ — a number that makes the loss at the start small.

## Remarks

- **What it means.** Take $\mu_{\max}T=10^6$ and an accuracy of one percent of the scale of the loss. Then (3) gives $21$ numbers, for any number of examples and any network in the lazy regime. The smallest eigenvalues, which belong to slow directions and are hard to compute, do not matter.
- **How sharp it is.** For the condition number $10^6$ and the accuracies $10^{-1}$, $10^{-2}$, $10^{-3}$ and $10^{-4}$ the least number of numbers lies between $4$ and $9$, $10$ and $16$, $16$ and $23$, and $22$ and $30$. The larger values are those of the summary of part 1. The smaller ones come from the proof of part 2 with computed coefficients $Q_i$ in place of the bound $Q$, for which $\varepsilon\,(1+\sum_iQ_i)<1$ is enough.
- **In a network.** Two-layer networks with tanh units learned $40$ examples by gradient descent on both layers. Eight numbers that were read at the start predicted the loss during the whole training. The largest error was $0.094$, $0.044$ and $0.017$ of the loss at the start for the widths $64$, $256$ and $1024$. It falls with the width, as the error of the lazy approximation does.
- **The two halves of the theorem are not in conflict.** Up to a fixed error a prediction may be zero as soon as the loss is below $\varepsilon$. So it says nothing about the last phase of training. Part 4 says that this phase cannot be summarized: how a small loss falls further depends on every direction. A relative accuracy $\varepsilon$ as long as $\mathcal{L}(t)\ge\delta$ follows from the absolute accuracy $\varepsilon\delta$, so it costs $\log\frac1{\varepsilon\delta}$ in place of $\log\frac1\varepsilon$.
- **It counts numbers and not work.** To compute the $\psi_j$ one needs functions of the kernel matrix, and the present residuals. To read them off an observed piece of the loss curve is another problem, which is badly conditioned.
- **The $\psi_j$ do not follow the equations** $\dot\psi_j=-2\nu_j\psi_j$ during training, as one could think from the form of the prediction. Only the sum that predicts the loss is right, up to $\varepsilon$.
- **It is one summary, read once.** The theorem is about a summary whose numbers are all fixed in advance. If the second number may be chosen after the first one is known, much fewer are enough, as [[krieg2024how]] show for vectors: about $\log_2q$ adaptive numbers are enough to recover the $q$ numbers $\psi_j$ to any accuracy.
- **What is known.** $O(\log\Gamma\log\frac1\varepsilon)$ exponentials with fixed rates approximate all exponentials with rates in an interval (Lemma 4.4 of [[gimbutas2020fast]]). The leading term in (5) is the number of singular values above $\varepsilon$ of the Laplace transform on $[\mu_{\min},\mu_{\max}]$ ([[misawa2026analytic]], equation 30, for a kernel with two such halves). So the upper bound and the constant belong to numerical analysis. We did not find in earlier work that continuous summaries of any kind, with any way to predict, cannot do better, nor parts 3 and 4, nor what they mean for training.
- **What it does not cover.** Networks that learn features, noise, and the loss on new data. For nonlinear training [[An exact prediction of the loss curve needs one number for each distinct curvature at a critical point]] gives a lower bound for exact predictions, and [[At every width the path of training with a bounded analytic activation stays near a subspace of few dimensions]] gives an upper bound for predictions with an error.
