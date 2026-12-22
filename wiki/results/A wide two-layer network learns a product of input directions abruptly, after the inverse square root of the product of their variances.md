---
type: result
summary: "If no input direction dominates the variance, an infinitely wide two-layer network with random signs learns a product of directions in one abrupt drop of the loss, at a time set by the inverse square root of the product of their variances."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: product-learning-time
assumes: ["[[Centred Gaussian inputs with any positive definite covariance]]", "[[The largest input variance is small against a root of the product of the target's variances]]", "[[A single multivariate Hermite polynomial as the target]]", "[[Two-layer network (definition)]]", "[[Smooth activation with bounded derivatives up to a fixed order]]", "[[Independent random signs and fixed sizes of the weights]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite-width limit]]"]
uses: ["[[Mean-field limit (definition)]]", "[[Population risk]]", "[[Hermite eigensystem]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
about: ["[[Learning order from the data distribution]]", "[[Spectral bias]]", "[[Neural scaling laws]]"]
models: ["[[Two-layer network]]"]
supports: ["[[The time a network needs to learn one Hermite polynomial follows the inverse square root of its kernel eigenvalue]]"]
review: draft
---

The inputs $x\in\mathbb{R}^d$ are centred Gaussian. In their principal axes the coordinates $x_j$ are independent, with the variances $\gamma_j>0$. Let $\sum_j\gamma_j=1$, and let $\gamma_{\max}$ be the largest variance. The target is a product of $q\ge2$ different coordinates, each scaled to variance one:

$$f^\star(x)=\prod_{i\in\mathcal{S}}\frac{x_i}{\sqrt{\gamma_i}},\qquad \lvert\mathcal{S}\rvert=q,\qquad \mu=\prod_{i\in\mathcal{S}}\gamma_i .$$

The model is the [[Mean-field limit (definition)|mean-field limit]] of a [[Two-layer network (definition)|two-layer network]] without biases, $f_t(x)=\mathbb{E}\,a_t\,\varphi(w_t^\top x)$, where the mean is over the law of a unit $(a_t,w_t)$. Every unit follows the gradient flow of the [[Population risk|population risk]] $\frac12\mathbb{E}\,(f_t(x)-f^\star(x))^2$ in the mean-field scaling:

$$\dot a_t=\mathbb{E}_x\bigl[(f^\star-f_t)\,\varphi(w_t^\top x)\bigr],\qquad \dot w_t=a_t\,\mathbb{E}_x\bigl[(f^\star-f_t)\,\varphi'(w_t^\top x)\,x\bigr].\tag{1}$$

The derivatives of $\varphi$ of the orders $1,\dots,q+2$ are bounded and continuous, and $g_q=\mathbb{E}\,\varphi^{(q)}(G)\ne0$ for a standard normal $G$. At the start [[Independent random signs and fixed sizes of the weights|the signs of all weights are independent and equally likely]], and the sizes are $\lvert a\rvert=a_0\ge0$, $\lvert w_i\rvert=u_i>0$ for $i\in\mathcal{S}$, and one for all other input weights.

For $0<\varepsilon<1$ let $T_\varepsilon$ be the first time at which the risk is at most $\varepsilon$ times its value at the start. Take a sequence of such problems in which $q$, $\varphi$, $a_0$ and the numbers $u_i$ stay the same and [[The largest input variance is small against a root of the product of the target's variances|no variance is too large against the product $\mu$]]:

$$\frac{\gamma_{\max}^{\,q+1}}{\mu}\to0 .\tag{2}$$

Then $\mu\to0$, and for every $\varepsilon\in(0,1)$

$$\lvert g_q\rvert\sqrt{\mu}\;T_\varepsilon\;\longrightarrow\;s^\star=\int_0^\infty\frac{\mathrm{d}\varrho}{2\sqrt{(a_0^2+\varrho)\prod_{i\in\mathcal{S}}(u_i^2+\varrho)}} .\tag{3}$$

The limit is the same for every $\varepsilon$. So in the time $s=\lvert g_q\rvert\sqrt\mu\,t$ the curve of the risk tends to a step: it is flat up to $s^\star$ and zero after it. If all weights have the size one at the start, $s^\star=\frac1{q-1}$.

> [!notation]
> - $\gamma_j$ — the variance of the $j$-th principal component of the input, and $\gamma_{\max}$ the largest one.
> - $\mathcal{S}$ — the set of the input coordinates in the target.
> - $q$ — the number of these coordinates, which is the degree of the target.
> - $\mu$ — the product of the variances of these coordinates.
> - $a_t$ — the output weight of a unit at time $t$. The input weights of the unit are $w_t$, and $w_i$ is the one on coordinate $i$.
> - $a_0$ — the size of the output weights at the start.
> - $u_i$ — the size of the input weights on coordinate $i$ at the start.
> - $G$ — a standard normal random variable.
> - $g_q$ — the mean of the $q$-th derivative of the activation under the standard normal law. In the proof $g(\rho)$ is its mean at a normal variable with the variance $\rho^2$, so $g_q=g(1)$.
> - $T_\varepsilon$ — the first time at which the risk is at most $\varepsilon$ times its value at the start.
> - $\varepsilon$ — a number between 0 and 1.
> - $s$ — the time in units of $1/(\lvert g_q\rvert\sqrt\mu)$. $s^\star$ is the limiting learning time in these units. In the proof $s_\vartheta$ is the first time at which the overlap is at least $1-\vartheta$.
> - $\alpha$ — the exponent of a power law of the variances.
> - $\varrho$ — a variable of integration. In the proof it is the growth of a squared weight.

## Proof

$C$ is a constant that may change from line to line. It depends on $q$, $\varphi$, $a_0$, the $u_i$ and $\vartheta$ (chosen in Step 3), and not on the variances. In Step 3 it may also depend on $K_1$ until $K_1$ is chosen. $M$ is a bound on the derivatives of $\varphi$ of the orders 1 to $q+2$. $\lVert\cdot\rVert$ and $\langle\cdot,\cdot\rangle$ are the norm and the inner product of functions of $x$ in $L_2$, and $z_j=x_j/\sqrt{\gamma_j}$. By (2) and $\mu\le\gamma_{\max}^q$, $\gamma_{\max}\to0$ and $\mu\to0$. For numbers $v_j$ and a set $\mathcal{A}$ of coordinates write $v^{\mathcal{A}}=\prod_{j\in\mathcal{A}}v_j$.

**Step 1: symmetry.** The velocities in (1) are locally Lipschitz in the state of the units. The risk does not increase along the flow, so $\lVert f^\star-f_t\rVert\le\lVert f^\star-f_0\rVert$, and by this $\lvert\dot a_t\rvert\le\lVert f^\star-f_0\rVert(\lvert\varphi(0)\rvert+M\lVert w_t\rVert)$ and $\lVert\dot w_t\rVert\le\lVert f^\star-f_0\rVert M\lvert a_t\rvert$. So the weights grow at most exponentially, and the flow exists for all times and is unique. For $j\notin\mathcal{S}$ consider the reflection that changes the sign of $w_j$, and for $i\in\mathcal{S}$ the one that changes the signs of $a$ and $w_i$. They leave the law of the units at the start unchanged. If the law of the units is unchanged by them, then $f_t$ is odd in each $x_i$ with $i\in\mathcal{S}$ and even in every other $x_j$, as $f^\star$ is, and then the flow (1) commutes with the reflections. By uniqueness this holds at all times. Let $V$ be the space of functions with this symmetry and $\Pi$ the orthogonal projection onto it. So $r_t=f^\star-f_t\in V$, and in (1) $\varphi(w^\top x)$ and $\varphi'(w^\top x)x_j$ can be replaced by their projections. At the start $f_0=0$, because the sign of $a$ is independent of the rest. So $\lVert r_t\rVert\le\lVert r_0\rVert=1$.

Up to these reflections there are at most two kinds of units, according to the sign of $g_q\,a\prod_{i\in\mathcal{S}}w_i$ at the start. If $a_0>0$, half of the units are of the positive kind and half of the negative one. If $a_0=0$, all units are equal up to reflections. We represent a unit by its image that has $w_i>0$ for $i\in\mathcal{S}$ at the start, and write $A=\frac{g_q}{\lvert g_q\rvert}\,a$ and $U_i=w_i$ for the image. So $A$ starts at $a_0$ for the positive kind and at $-a_0$ for the negative one.

**Step 2: one unit.** For $w\in\mathbb{R}^d$ let $v_j=\sqrt{\gamma_j}\,w_j$, $\rho^2=\sum_jv_j^2$, $Q=\sum_jv_j^4$ and $g(\rho)=\mathbb{E}\,\varphi^{(q)}(\rho G)$. *Then*

$$\bigl\lVert\Pi\,\varphi(w^\top x)-v^{\mathcal{S}}g(\rho)f^\star\bigr\rVert\le M\sqrt Q\,\bigl\lvert v^{\mathcal{S}}\bigr\rvert,\tag{4}$$

$$\bigl\lVert\Pi\bigl[z_i\varphi'(w^\top x)\bigr]-v^{\mathcal{S}\setminus i}g(\rho)f^\star\bigr\rVert\le3M\sqrt Q\,\bigl\lvert v^{\mathcal{S}\setminus i}\bigr\rvert\quad(i\in\mathcal{S}),\qquad \bigl\lVert\Pi\bigl[z_j\varphi'(w^\top x)\bigr]\bigr\rVert\le3M\,\bigl\lvert v_jv^{\mathcal{S}}\bigr\rvert\quad(j\notin\mathcal{S}).\tag{5}$$

*A formula for projections.* For a set $\mathcal{A}$ of coordinates let $\Pi_{\mathcal{A}}$ be the projection onto the functions that are odd in each coordinate of $\mathcal{A}$ and even in the others. For a function $\tau$ of one variable, $\Pi_{\mathcal{A}}\tau(w^\top x)$ is the mean of $\varsigma^{\mathcal{A}}\tau(\sum_j\varsigma_jv_jz_j)$ over independent random signs $\varsigma_j$. Let $\kappa_\tau(y)=\mathbb{E}\,\tau(G_1)\tau(G_2)$ for a centred Gaussian pair with variances $\rho^2$ and covariance $y$. Then $\lVert\Pi_{\mathcal{A}}\tau(w^\top x)\rVert^2=\langle\tau(w^\top x),\Pi_{\mathcal{A}}\tau(w^\top x)\rangle=\mathbb{E}_\varsigma\bigl[\varsigma^{\mathcal{A}}\kappa_\tau(\sum_j\varsigma_jv_j^2)\bigr]$. The derivative of $\kappa_\tau$ is $\kappa_{\tau'}$, and half the difference of a function at $y+v_j^2$ and $y-v_j^2$ is $v_j^2$ times the mean of its derivative at $y+\tau_jv_j^2$ with $\tau_j$ uniform on $[-1,1]$. Doing this for each coordinate in $\mathcal{A}$ gives

$$\lVert\Pi_{\mathcal{A}}\tau(w^\top x)\rVert^2=\bigl(v^{\mathcal{A}}\bigr)^2\,\mathbb{E}\,\kappa_{\tau^{(\lvert\mathcal{A}\rvert)}}(Y),\qquad Y=\sum_{j\in\mathcal{A}}\tau_jv_j^2+\sum_{j\notin\mathcal{A}}\varsigma_jv_j^2 .\tag{6}$$

Here $\lvert Y\rvert\le\rho^2$, $\mathbb{E}\,Y=0$ and $\mathbb{E}\,Y^2\le Q$.

*Proof of (4).* By partial integration, $\langle\varphi(w^\top x),f^\star\rangle=v^{\mathcal{S}}g(\rho)$. In (6) with $\tau=\varphi$ and $\mathcal{A}=\mathcal{S}$, $\kappa_{\varphi^{(q)}}(0)=g(\rho)^2$, and the second derivative of $\kappa_{\varphi^{(q)}}$ is $\kappa_{\varphi^{(q+2)}}$, which is at most $M^2$ in size. So $\lVert\Pi\varphi(w^\top x)\rVert^2\le(v^{\mathcal{S}})^2(g(\rho)^2+\frac12M^2Q)$, and Pythagoras gives (4).

*Proof of (5).* Let $\partial_j$ be the derivative with respect to $z_j$ and $\partial_j^\ast$ its adjoint, so that $z_jh=\partial_jh+\partial_j^\ast h$ and $\lVert\partial_j^\ast h\rVert^2=\lVert h\rVert^2+\lVert\partial_jh\rVert^2$. Take $h=\varphi'(w^\top x)$, so $\partial_jh=v_j\varphi''(w^\top x)$. Both $\partial_j$ and $\partial_j^\ast$ change the parity in $z_j$. Hence for $i\in\mathcal{S}$

$$\Pi[z_ih]=v_i\,\Pi\varphi''(w^\top x)+\partial_i^\ast\,\Pi_{\mathcal{S}\setminus i}h .$$

By (6) the first term has at most the norm $v_i^2M\lvert v^{\mathcal{S}\setminus i}\rvert\le M\sqrt Q\lvert v^{\mathcal{S}\setminus i}\rvert$. The second has the inner product $\langle h,\partial_if^\star\rangle=v^{\mathcal{S}\setminus i}g(\rho)$ with $f^\star$, and the squared norm

$$\lVert\Pi_{\mathcal{S}\setminus i}h\rVert^2+v_i^2\lVert\Pi\varphi''(w^\top x)\rVert^2\le\bigl(v^{\mathcal{S}\setminus i}\bigr)^2\bigl(g(\rho)^2+\tfrac12M^2Q+M^2v_i^4\bigr).$$

By Pythagoras its part orthogonal to $f^\star$ has at most the norm $\sqrt{3/2}\,M\sqrt Q\,\lvert v^{\mathcal{S}\setminus i}\rvert$. Together this is the first part of (5). For $j\notin\mathcal{S}$, $\Pi[z_jh]=v_j\Pi\varphi''(w^\top x)+\partial_j^\ast\Pi_{\mathcal{S}\cup j}h$. By (6), $\lVert\Pi_{\mathcal{S}\cup j}h\rVert\le M\lvert v_jv^{\mathcal{S}}\rvert$ and $\lVert\partial_j\Pi_{\mathcal{S}\cup j}h\rVert=\lvert v_j\rvert\lVert\Pi\varphi''(w^\top x)\rVert\le M\lvert v_jv^{\mathcal{S}}\rvert$, which gives the second part.

*The equations in the slow time.* Let $c_t=\langle f_t,f^\star\rangle$ be the overlap. Then $\lvert1-c_t\rvert\le\lVert r_t\rVert\le1$. Since $\sqrt{\gamma_i}\,v^{\mathcal{S}\setminus i}=\sqrt\mu\,w^{\mathcal{S}\setminus i}$ and $v^{\mathcal{S}}=\sqrt\mu\,w^{\mathcal{S}}$, (1), (4) and (5) give in the time $s=\lvert g_q\rvert\sqrt\mu\,t$, for a unit of either kind,

$$\frac{\mathrm{d}A}{\mathrm{d}s}=U^{\mathcal{S}}\,(1-c+e_0),\qquad \frac{\mathrm{d}U_i}{\mathrm{d}s}=A\,U^{\mathcal{S}\setminus i}\,(1-c+e_i),\qquad \Bigl\lvert\frac{\mathrm{d}\log\lvert w_j\rvert}{\mathrm{d}s}\Bigr\rvert\le C\gamma_j\bigl\lvert AU^{\mathcal{S}}\bigr\rvert\ (j\notin\mathcal{S}),\tag{7}$$

where the numbers $e_0$ and $e_i$ depend on the time and the kind and are at most $C(\sqrt Q+\lvert\rho-1\rvert)$ in size, because $\lvert g(\rho)-g_q\rvert\le M\lvert\rho-1\rvert$. Averaging the first projection over the units gives

$$c=\sqrt\mu\,\lvert g_q\rvert\;\mathbb{E}\Bigl[AU^{\mathcal{S}}\frac{g(\rho)}{g_q}\Bigr],\qquad \lVert f-c f^\star\rVert\le M\sqrt\mu\;\mathbb{E}\bigl[\sqrt Q\,\lvert AU^{\mathcal{S}}\rvert\bigr].\tag{8}$$

**Step 3: the errors are small until the target is learned.** Without the errors and with $c=0$, (7) is

$$A'=U^{\mathcal{S}},\qquad U_i'=A\,U^{\mathcal{S}\setminus i}.\tag{9}$$

Then $A^2-U_i^2$ does not change. From $A=a_0$, $\varrho=A^2-a_0^2=U_i^2-u_i^2$ has the derivative $2AU^{\mathcal{S}}$, so $\varrho$ reaches a value $N$ at the time $s^\star(N)=\int_0^N\frac{\mathrm{d}\varrho}{2\sqrt{(a_0^2+\varrho)\prod_i(u_i^2+\varrho)}}$ and becomes infinite at $s^\star$, which is finite because $q\ge2$. From $A=-a_0<0$ all sizes fall at first. So at some time $\delta>0$, which we may take below $s^\star$, they are smaller than at the start. (If $a_0=0$, there is no negative kind. Then $\delta$ is any number in $(0,s^\star)$, and what follows on the negative kind is left out.) The sizes $\lvert A\rvert$, $\lvert U_i\rvert$ of any solution grow at most as fast as (9) allows for positive values, so after $\delta$ those of the negative kind stay below the solution from $(a_0,u)$ taken $\delta$ earlier. This remains so, with $\delta/2$ in place of $\delta$, if the right sides of (9) are multiplied by factors that are close to one until $\delta$ and at most $1+o(1)$ in size later. In particular the sizes of the negative kind are then bounded by a constant $N_-$ up to the time $s^\star+\delta/4$.

Fix $\vartheta\in(0,1)$ and let $s_\vartheta$ be the first time with $c\ge1-\vartheta$. Let $K_1$ be a constant to be chosen, let $\varepsilon'>0$ be a small number that depends on $\vartheta$, and let $s_1\le s_\vartheta$ be the first time at which one of the following happens: $c\ge1-\vartheta$; a size of the positive kind reaches $K_1\mu^{-1/(2(q+1))}$; a size of the negative kind reaches $2N_-$; some $\lvert w_j\rvert$ with $j\notin\mathcal{S}$ leaves $[1-\varepsilon',1+\varepsilon']$; $s=s^\star+\delta/4$. Up to $s_1$

$$Q\le\rho^2\max_jv_j^2\le C(1+\rho^2)\bigl(\gamma_{\max}\mu^{-1/(q+1)}+\gamma_{\max}\bigr)\to0$$

by (2), and $\lvert\rho^2-1\rvert\le\sum_{j\notin\mathcal{S}}\gamma_j\lvert w_j^2-1\rvert+\sum_{i\in\mathcal{S}}\gamma_i(U_i^2+1)\le3\varepsilon'+o(1)$. For small $\varepsilon'$ all errors in (7) are therefore at most $\vartheta/8$. For the positive kind the factors $1-c+e_0$ and $1-c+e_i$ are then at least $\frac78\vartheta$, so $A$ and the $U_i$ do not fall and stay positive, and $\mathrm{d}(A^2)/\mathrm{d}s\ge\vartheta AU^{\mathcal{S}}$, so

$$\int_0^{s_1}AU^{\mathcal{S}}\,\mathrm{d}s\le\frac{A(s_1)^2}{\vartheta}\le C\mu^{-1/(q+1)} .$$

By (7) and (2), $\log\lvert w_j\rvert$ changes by at most $C\gamma_{\max}\mu^{-1/(q+1)}\to0$ for the positive kind, and by at most $C\gamma_{\max}$ for the negative one. So the condition on $\lvert w_j\rvert$ is not what ends the stretch, $\rho\to1$, and the errors in (7) tend to zero uniformly up to $s_1$. By (7) again, $A^2-U_i^2$ changes by at most $o(1)\cdot(A^2-a_0^2)$ for the positive kind, where $o(1)$ goes to zero for each fixed $K_1$. Hence for small variances, with a constant $C$ that depends on $a_0$ and the $u_i$ only,

$$\tfrac12A^2-C\le U_i^2\le2A^2+C .\tag{10}$$

By (8), $c=\nu\sqrt\mu\,\lvert g_q\rvert\,AU^{\mathcal{S}}(1+o(1))+O(\sqrt\mu)$ with the values of the positive kind and with its share $\nu\in\{\frac12,1\}$. Since $c\le1-\vartheta$ up to $s_1$, $AU^{\mathcal{S}}\le C\mu^{-1/2}$, and with (10) all sizes of the positive kind are at most $K_2\mu^{-1/(2(q+1))}$, where $K_2$ does not depend on $K_1$ once the variances are small. With $K_1=2K_2$ this condition does not end the stretch either. Nor does the one on the negative kind, by the comparison above. The factors in (7) are at most $1+o(1)$ in size, because $\lvert1-c\rvert\le1$, and they are close to one until $\delta$: as long as the sizes of the positive kind are bounded, which they are up to $\delta<s^\star$, $c=O(\sqrt\mu)$. So $s_1$ is the smaller one of $s_\vartheta$ and $s^\star+\delta/4$.

**Step 4: the time.** Let $N$ be large and $s_N$ the first time at which $A^2-a_0^2=N$ for the positive kind. Up to the smaller one of $s_N$ and $s_1$, $c\le C_N\sqrt\mu$ by (8) and (10), and the errors in (7) tend to zero. So there (7) is a perturbation of (9) that vanishes in the limit, $c$ stays below $1-\vartheta$, and $A^2-a_0^2$ reaches $N$ at a time that tends to $s^\star(N)<s^\star$. Hence $s_N<s_1$ for small variances, and $s_N\to s^\star(N)$. After $s_N$ and before $s_1$, $U_i\ge A/2$ by (10) if $N$ is large, so

$$\frac{\mathrm{d}(A^2)}{\mathrm{d}s}\ge\vartheta AU^{\mathcal{S}}\ge\vartheta2^{-q}(A^2)^{(q+1)/2},$$

and $A^2$ would become infinite within the time $\frac{2^{q+1}}{\vartheta(q-1)}N^{-(q-1)/2}$. For large $N$ this is less than $\delta/8$, so $s_1=s_\vartheta$ and $s_\vartheta\le s_N+CN^{-(q-1)/2}$. As also $s_\vartheta\ge s_N$ in the limit, and $s^\star(N)\to s^\star$ as $N\to\infty$, $s_\vartheta\to s^\star$ for every $\vartheta\in(0,1)$.

**Step 5: the risk.** Relative to its start the risk is $\lVert r\rVert^2=(1-c)^2+\lVert f-cf^\star\rVert^2$. By (8) the last term is at most $C\sqrt\mu\,\sup\sqrt Q\;\mathbb{E}\lvert AU^{\mathcal{S}}\rvert\to0$ up to $s_\vartheta$. At a fixed time below $s^\star$, $c\to0$, so the relative risk tends to one. At the time $s_\vartheta\to s^\star$ it tends to $\vartheta^2$, and it does not increase. Choosing $\vartheta^2<\varepsilon$ gives (3). For $a_0=u_i=1$ the integral is $\int_0^\infty\frac12(1+\varrho)^{-(q+1)/2}\,\mathrm{d}\varrho=\frac1{q-1}$. ∎

> [!notation]
> - $C$ — a constant that may change from line to line. $C_N$ depends also on $N$.
> - $M$ — a bound on the derivatives of the activation of the orders 1 to $q+2$.
> - $z_j$ — the coordinate $x_j$ scaled to variance one.
> - $v_j$ — the weight $w_j$ in units in which the inputs have variance one. A set in the exponent stands for the product over the set, as in $v^{\mathcal{S}}$.
> - $\mathcal{A}$ — a set of coordinates.
> - $V$ — the space of the functions that are odd in each coordinate of $\mathcal{S}$ and even in the others.
> - $\Pi$ — the projection onto $V$. $\Pi_{\mathcal{A}}$ is the one for the set $\mathcal{A}$ in place of $\mathcal{S}$.
> - $r_t$ — the difference between the target and the network.
> - $A$ — the output weight of a unit, up to reflections and the sign of $g_q$.
> - $U_i$ — the input weight on coordinate $i$, up to reflections.
> - $\rho^2$ — the variance of $w^\top x$.
> - $Q$ — the sum of the fourth powers of the $v_j$.
> - $\tau$ — a function of one variable, and $\tau_j$ a random variable that is uniform on $[-1,1]$.
> - $\varsigma_j$ — independent random signs. $\varepsilon'$ is a small number.
> - $\kappa_\tau$ — the mean of the product of the values of $\tau$ at two correlated normal variables, as a function of their covariance $y$.
> - $Y$ — a random covariance.
> - $h$ — a function of the input.
> - $c_t$ — the overlap of the network with the target.
> - $e_0$, $e_i$ — the relative errors in the velocities of $A$ and $U_i$.
> - $N$ — a level of the growth of the squared weights, and $s_N$ the time at which it is reached, with the limit $s^\star(N)$.
> - $\delta$ — a time at which the weights of the negative kind are smaller than at the start.
> - $N_-$ — a bound on the weights of the negative kind.
> - $\vartheta$ — a number between 0 and 1.
> - $K_1$, $K_2$ — constants that bound the weights of the positive kind.
> - $\nu$ — the share of the units of the positive kind.

## Remarks

- **What decides the time.** While nothing is learned, the units grow by (9), which has no variances in it: they enter only through the unit of time. The growth is so fast at the end that the weights would become infinite at $s^\star$. When the overlap reaches order one, the weights in the target's directions are of the order of $\mu^{-1/(2(q+1))}$. Condition (2) says that even then no direction has a substantial share of the variance of $w^\top x$, so that the nonlinearity acts only through $g_q$.
- **The variances alone set the order among products of the same degree.** With the same $q$, $a_0$ and sizes $u_i$ on the target's directions, the times of two targets are in the inverse ratio of the square roots of their $\mu$, so the one with the larger $\mu$ is learned first. Targets of different degrees are also compared through $g_q$ and $s^\star$.
- **Condition (2).** For equal variances $\gamma_j=1/d$ the ratio is $1/d$. For uneven variances (2) needs a largest variance that goes to zero and a target whose directions have not much less variance than the largest. If $\gamma_j$ is proportional to $j^{-\alpha}$, it fails for $\alpha>1$, where the first direction keeps a fixed share of the variance. For $0<\alpha\le1$ it holds for targets on fixed directions as $d\to\infty$, for $\alpha=1$ only at the rate $1/\log d$.
- **The reduced model.** [[turnbull2026feature]] derive the integral in (3), with $a_0=0$, from a model that has one weight for each direction and one output weight for the target ([[A reduced model of a two-layer network gives the time to learn a Hermite polynomial as an integral over the output weight]]). The theorem proves it for the mean-field limit, for products of different directions. For weights with Gaussian sizes it is false in the limit: [[From Gaussian weights a wide two-layer network learns a product of input directions faster than the inverse square root law by a power of a logarithm]].
- **The check.** The experiment follows the exact flow for $\gamma_j=1/d$. For $q=2$ and $d=512$ the risk reaches 9/10 of its start at $s=0.79$ and 1/10 at $s=1.00$, and for $d=2^{17}$ at $0.97$ and $0.99$, against the limit 1. For $q=3$ and $d=8192$ the times are $0.499$ and $0.501$, against $\frac12$. With $a_0=2$ and $u_i=1$, for $q=2$ and $d=2^{17}$, they are $0.73$ and $0.75$, against $\log(2+\sqrt3)/\sqrt3=0.760$.
- **What it does not cover.** Finite width, a finite sample and SGD. Targets with a repeated direction, such as $x_1^2-\gamma_1$, where the network also learns components of lower degree that the symmetry does not exclude. Targets with several terms. For $q=1$ the growth in (9) is exponential and not a blow-up. The same heuristics then give $T\approx\log(1/\mu)/(4\lvert g_1\rvert\sqrt\mu)$ for weights of size one, which is not proved here. An upper bound of this form, with the same factor $\frac14$, is proved for a network with a fast second layer: [[With a fast second layer a two-layer network learns the constant and then the linear part of a single-index target]].
- **Earlier work on the exponent.** [[karkada2026predicting]] report that the number of steps follows a line of slope $-\frac12$ in the eigenvalue, for networks of three layers and without a fit of the slope. [[turnbull2026feature]] derive this exponent, with the constant, from the reduced model.
- **Earlier work on the growth.** System (9) and the abrupt drop that it causes are known. [[barak2022hidden]] prove both for one product of linear units on separate blocks of bits (Theorem 6), and [[berthier2024learning]] prove an abrupt drop in a simplified mean-field model with one direction (Theorem 1). For the mean-field flow of a network on isotropic Gaussian inputs, [[glasgow2025propagation]] bound the time for a target of one direction from above, in the order of $d$, and [[chen2024mean]] show that no fixed time suffices as $d$ grows for targets such as a product of directions. For parities of coordinates with different scales, [[nitanda2024improved]] bound the time of a noisy and regularized flow from above. A search of the literature on 22 December 2026 found no proof of (3), that is, of the constant and of the dependence on the variances.
