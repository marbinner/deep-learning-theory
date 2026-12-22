---
type: result
summary: "From Gaussian weights, if all input variances are small enough, a wide two-layer network learns a product of q directions in a time of the order of the inverse root of their variances' product, divided by a logarithm to the power (q-1)/2."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: product-learning-time
assumes: ["[[Centred Gaussian inputs with any positive definite covariance]]", "[[The largest input variance is smaller by a power than a root of the product of the target's variances]]", "[[A single multivariate Hermite polynomial as the target]]", "[[Two-layer network (definition)]]", "[[Smooth activation with bounded derivatives up to a fixed order]]", "[[Bounded activation]]", "[[Standard normal weights on the target's coordinates and an output weight that is standard normal or zero]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite-width limit]]"]
uses: ["[[Mean-field limit (definition)]]", "[[Population risk]]", "[[Hermite eigensystem]]"]
proof-uses: ["[[A wide two-layer network learns a product of input directions abruptly, after the inverse square root of the product of their variances]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
about: ["[[Learning order from the data distribution]]", "[[Spectral bias]]", "[[Neural scaling laws]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Take the inputs, the target $f^\star(x)=\prod_{i\in\mathcal{S}}x_i/\sqrt{\gamma_i}$ of degree $q=\lvert\mathcal{S}\rvert\ge2$, the network and the mean-field gradient flow of the population risk as in [[A wide two-layer network learns a product of input directions abruptly, after the inverse square root of the product of their variances]], with the same condition on the activation $\varphi$. Suppose in addition that [[Bounded activation|$\varphi$ itself is bounded]] and that [[The largest input variance is smaller by a power than a root of the product of the target's variances|the variances satisfy]], for some $\beta>0$,

$$\gamma_{\max}^{\,q+1}\le\mu^{1+\beta},\qquad \mu=\prod_{i\in\mathcal{S}}\gamma_i .\tag{1}$$

Change the start: the weights are independent, [[Standard normal weights on the target's coordinates and an output weight that is standard normal or zero|the input weights on the coordinates in $\mathcal{S}$ are standard normal]], and the other input weights are symmetric with variance one and fourth moments of at most $C_4$. The output weights are either all standard normal or all zero.

For $\vartheta\in(0,1)$ let $T_\vartheta$ be the first time at which the overlap $c_t=\mathbb{E}\,f_t(x)f^\star(x)$ is at least $1-\vartheta$. Then there are positive constants $c_1$, $c_2$ and $\mu_0$ that depend on $q$, $\varphi$, $\beta$, $\vartheta$ and $C_4$ only, such that for $\mu\le\mu_0$

$$\frac{c_1}{\sqrt\mu\,\bigl(\log\frac1\mu\bigr)^{(q-1)/2}}\;\le\;T_\vartheta\;\le\;\frac{c_2}{\sqrt\mu\,\bigl(\log\frac1\mu\bigr)^{(q-1)/2}} .\tag{2}$$

Up to the time on the left the risk stays at its value at the start, up to a factor $1+o(1)$ as $\mu\to0$.

> [!notation]
> - $\gamma_j$ — the variance of the $j$-th principal component of the input, and $\gamma_{\max}$ the largest one.
> - $\mathcal{S}$ — the set of the input coordinates in the target.
> - $q$ — the number of these coordinates, which is the degree of the target.
> - $\mu$ — the product of the variances of these coordinates.
> - $\beta$ — a positive number that says how much smaller than allowed by $\mu$ the largest variance is.
> - $C_4$ — a bound on the fourth moments of the weights.
> - $c_t$ — the overlap of the network with the target at time $t$.
> - $\vartheta$ — a number between 0 and 1.
> - $T_\vartheta$ — the first time at which the overlap is at least $1-\vartheta$.
> - $c_1$, $c_2$ — constants that do not depend on the variances. The bound holds for $\mu$ up to a third one, $\mu_0$.

## Proof

The symbols $g_q$, $\Pi$, $v_j$, $\rho$, $Q$ and $r_t$ and the formulas (4) to (6) are those of [[A wide two-layer network learns a product of input directions abruptly, after the inverse square root of the product of their variances|the theorem for weights of fixed sizes]]. $M\ge1$ is a bound on $\varphi$ and on its derivatives of the orders 1 to $q+2$, and $C$ is a constant that may change from line to line and depends on $q$, $\varphi$, $\beta$, $\vartheta$ and $C_4$. By (1), $\gamma_{\max}\le\mu^{(1+\beta)/(q+1)}$.

**Step 1: the flow and its symmetry.** For a given continuous path $r_t$ in $L_2$ the unit $(a_t,w_t)$ solves $\dot a=\langle r,\varphi(w^\top x)\rangle$, $\dot w=a\langle r,\varphi'(w^\top x)x\rangle$. If $\lVert r_t\rVert\le1$, then

$$\lvert\dot a_t\rvert\le M,\qquad\lvert a_t\rvert\le\lvert a_0\rvert+Mt,\qquad\lVert\dot w_t\rVert\le M\lvert a_t\rvert .\tag{3}$$

Consider first the paths with $\lVert r_t\rVert\le2$. For them (3) holds with $2M$ in place of $M$, and the difference of the solutions for two paths grows at most at the rate $C(1+\lvert a_0\rvert+t)$. As $a_0$ is Gaussian or zero, $\mathbb{E}\exp(Ct(1+\lvert a_0\rvert+t))$ is finite, and the network of the units of a path changes at a bounded rate on every bounded interval of times. So on a short interval that begins with $\lVert r\rVert\le1$, the map from a path $r$ to $f^\star$ minus the network of its units keeps the paths with $\lVert r_t\rVert\le2$ and is a contraction there. Its fixed point is a flow on this interval, with $\frac{\mathrm{d}}{\mathrm{d}t}\frac12\lVert r_t\rVert^2=-\mathbb{E}\bigl[\dot a_t^2+\lVert\dot w_t\rVert^2\bigr]$. By this identity $\lVert r_t\rVert\le1$ at its end, so (3) holds as written and the construction can be repeated from there. The length of the intervals is bounded below on every bounded interval of times. So the flow exists for all times and is unique. The law of the units at the start is unchanged by the reflections of the other theorem, and by a change of the sign of $a$ alone. As there, $r_t$ is odd in the coordinates in $\mathcal{S}$ and even in the others at all times, and $f_0=0$, so that indeed $\lVert r_0\rVert=1$.

**Step 2: the lower bound.** By (6) of the other theorem $\lVert\Pi\varphi(w^\top x)\rVert\le M\lvert v^{\mathcal{S}}\rvert$, and by the proof of (5) there

$$\lVert\Pi[z_i\varphi'(w^\top x)]\rVert\le M\lvert v^{\mathcal{S}\setminus i}\rvert(1+2v_i^2)\qquad(i\in\mathcal{S}).$$

Let $P_t$ be the largest of the numbers $\lvert a_t\rvert$ and $\lvert w_{t,i}\rvert$, $i\in\mathcal{S}$. While $P_t\le\gamma_i^{-1/2}$ for all $i\in\mathcal{S}$, $v_i^2\le1$, so

$$P_t\ \text{grows at most at the rate}\ 3M\sqrt\mu\,P_t^{\,q}.$$

Let $\Lambda_\mu=\sqrt{2\log(1/\mu)}$ and

$$t_\mu=\frac{1-2^{1-q}}{3M(q-1)}\cdot\frac{1}{\sqrt\mu\,\Lambda_\mu^{q-1}},$$

which is the time in which a solution of $\dot P=3M\sqrt\mu\,P^q$ grows from $\Lambda_\mu$ to $2\Lambda_\mu$. For small $\mu$, $2\Lambda_\mu\le\gamma_i^{-1/2}$ for $i\in\mathcal{S}$. So a unit with $P_0\le\Lambda_\mu$ has $P_t\le2\Lambda_\mu$ up to $t_\mu$. By partial integration $\langle\varphi(w^\top x),f^\star\rangle=v^{\mathcal{S}}g(\rho)$, so these units contribute at most $M\sqrt\mu\,(2\Lambda_\mu)^{q+1}$ to $c_t$, which goes to zero. The other units have the probability $\mathbb{P}(P_0>\Lambda_\mu)\le2(q+1)\mathrm{e}^{-\Lambda_\mu^2/2}=2(q+1)\mu$. By (3) and the bound $\lvert\langle\varphi(w^\top x),f^\star\rangle\rvert\le M$ they contribute at most

$$M\,\mathbb{E}\bigl[\lvert a_0\rvert;\,P_0>\Lambda_\mu\bigr]+M^2t_\mu\,\mathbb{P}(P_0>\Lambda_\mu)\le C\sqrt\mu,$$

by the Cauchy–Schwarz inequality for the first term. So $c_t\to0$ uniformly up to $t_\mu$, which is less than $1-\vartheta$ for small $\mu$. This is the left side of (2). The relative risk is $\lVert r_t\rVert^2\ge(1-c_t)^2\to1$ up to this time.

**Step 3: the units that start large.** Let $\varepsilon_0=\frac{\beta}{4(q+1)}$, $\Lambda^2=\varepsilon_0\log\frac1\mu$, and let $\varepsilon'$ and $\kappa_0$ be small numbers that depend on $q$, $\varphi$ and $\vartheta$. Call a unit good if at the start all $\lvert w_i\rvert$ with $i\in\mathcal{S}$ lie in $[\Lambda,2\Lambda]$, if $\lvert a\rvert$ lies there too and $g_q\,a\prod_{i\in\mathcal{S}}w_i>0$ (this only for Gaussian output weights), if $\sum_{j\notin\mathcal{S}}\gamma_jw_j^2$ lies in $[1-\varepsilon',1+\varepsilon']$ and if $\sum_{j\notin\mathcal{S}}\gamma_j^2w_j^4\le\varepsilon'^2$. The last two sums have the means $1-O(\gamma_{\max})$ and $O(\gamma_{\max})$, and the variance of the first is $O(\gamma_{\max})$. So these conditions hold with a probability that tends to one, independently of the others. A standard normal variable has its size in $[\Lambda,2\Lambda]$ with a probability of at least $2\mathrm{e}^{-\Lambda^2}$ if $\Lambda$ is large. For small $\mu$ therefore

$$\mathbb{P}(\text{good})\ge\tfrac14\bigl(2\mathrm{e}^{-\Lambda^2}\bigr)^{q+1}\ge\mu^{(q+1)\varepsilon_0}=\mu^{\beta/4}.\tag{4}$$

*Suppose that $c_t<1-\vartheta$ up to a time $t_2$, to be chosen. Then every good unit has $\lvert a_t\rvert\ge Y=\sqrt{\kappa_0/\gamma_{\max}}$ at some time $t\le t_2$.* Reflect the unit so that $w_i>0$ for $i\in\mathcal{S}$. We take $g_q>0$, since a negative $g_q$ only changes the sign of $a$. So $a\ge0$ at the start. Consider the times up to which $a\le Y$, $w_i\le4Y$ for $i\in\mathcal{S}$, and $w_j$ for $j\notin\mathcal{S}$ has changed by a factor in $[1-\varepsilon',1+\varepsilon']$. There $v_i^2\le16\kappa_0$, so $Q$ and $\lvert\rho^2-1\rvert$ are as small as we like if $\varepsilon'$ and $\kappa_0$ are small, and as in (7) of the other theorem

$$\dot a=\lvert g_q\rvert\sqrt\mu\,w^{\mathcal{S}}(1-c+e_0),\qquad\dot w_i=\lvert g_q\rvert\sqrt\mu\,a\,w^{\mathcal{S}\setminus i}(1-c+e_i),\qquad\lvert e_0\rvert,\lvert e_i\rvert\le\tfrac{\vartheta}{16}.\tag{5}$$

Since $1-c>\vartheta$, all these weights grow, and $\frac{\mathrm{d}}{\mathrm{d}t}a^2\ge\vartheta\lvert g_q\rvert\sqrt\mu\,aw^{\mathcal{S}}$. So $\int\lvert g_q\rvert\sqrt\mu\,aw^{\mathcal{S}}\,\mathrm{d}t\le Y^2/\vartheta$, and by (5) of the other theorem $\log\lvert w_j\rvert$ changes by at most $C\gamma_{\max}Y^2/\vartheta=C\kappa_0/\vartheta$ for $j\notin\mathcal{S}$, which is less than $\varepsilon'/2$ if $\kappa_0$ is small. Moreover $a^2-w_i^2$ changes by at most $\frac14(a_t^2-a_0^2)$, and at the start it lies between $-4\Lambda^2$ and $3\Lambda^2$. Hence

$$w_i\ge\Lambda,\qquad w_i^2\ge\tfrac34a^2-3\Lambda^2,\qquad w_i^2\le\tfrac54a^2+4\Lambda^2 .$$

The first two give $w_i\ge a/3$: if $a^2\ge8\Lambda^2$ by the second, and otherwise by the first. The third gives $w_i<4Y$ if $\mu$ is small. So of the conditions on this stretch only $a\le Y$ can fail first. On it $\dot a\ge\frac\vartheta2\lvert g_q\rvert\sqrt\mu\,\max(\Lambda,a/3)^q$, so it ends before

$$t_2=\int_0^\infty\frac{2\,\mathrm{d}a}{\vartheta\,\lvert g_q\rvert\sqrt\mu\,\max(\Lambda,a/3)^q}=\frac{6q}{(q-1)\,\vartheta\,\lvert g_q\rvert\,\sqrt\mu\,\Lambda^{q-1}} .$$

**Step 4: the upper bound.** Suppose that $c_t<1-\vartheta$ up to $t_2$. By Step 3 the output weight of every good unit grows from $Y/2$ to $Y$ before $t_2$, where $Y/2\ge2\Lambda$ if $\mu$ is small. Meanwhile $\dot a\ge\frac\vartheta2\lvert g_q\rvert\sqrt\mu\,(Y/6)^q$, so

$$\int_0^{t_2}\dot a_t^2\,\mathrm{d}t\ge\frac Y2\cdot\frac\vartheta2\lvert g_q\rvert\sqrt\mu\,\Bigl(\frac Y6\Bigr)^q\ge\frac{\sqrt\mu}{C}\,\gamma_{\max}^{-(q+1)/2}\ge\frac1C\,\mu^{-\beta/2}$$

by (1). By (4) the mean over all units is at least $\frac1C\mu^{-\beta/4}$. But by Step 1 it is at most $\frac12\lVert r_0\rVert^2=\frac12$. For small $\mu$ this is a contradiction, so $T_\vartheta\le t_2$, which is the right side of (2). ∎

> [!notation]
> - $M$ — a bound on the activation and its derivatives.
> - $C$ — a constant that may change from line to line.
> - $a_t$ — the output weight of a unit at time $t$. Its input weights are $w_t$, and $w_i$ is the one on coordinate $i$. A set in the exponent stands for the product over the set, as in $w^{\mathcal{S}}$.
> - $g_q$ — the mean of the $q$-th derivative of the activation at a standard normal variable, and $g(\rho)$ the one at a normal variable with the variance $\rho^2$.
> - $\Pi$ — the projection onto the functions that are odd in the coordinates in $\mathcal{S}$ and even in the others.
> - $z_i$ — the coordinate $x_i$ scaled to variance one.
> - $v_j$ — the weight $w_j$ times $\sqrt{\gamma_j}$.
> - $\rho^2$, $Q$ — the sums of the squares and of the fourth powers of the $v_j$.
> - $r_t$ — the difference between the target and the network.
> - $P_t$ — the largest size among the output weight and the weights on the coordinates in $\mathcal{S}$.
> - $\varepsilon_0$, $\varepsilon'$, $\kappa_0$ — small numbers.
> - $\Lambda$ — a size that enough units exceed at the start. Few units exceed $\Lambda_\mu$.
> - $Y$ — the size up to which a good unit is followed.
> - $e_0$, $e_i$ — the relative errors in the velocities.
> - $\alpha$ — the exponent of a power law of the variances, in the remarks.

## Remarks

- **Where the logarithm comes from.** A unit whose weights are twice as large at the start grows to infinity $2^{q-1}$ times earlier. In a Gaussian law the units with weights of the order of $\sqrt{\log(1/\mu)}$ are a small power of $\mu$ of all units. That is enough, because a unit that has grown carries a large weight. So the target is learned by a small share of the units, those that started large.
- **What it says about the slope one half.** With (2), $\sqrt\mu\,T$ goes to zero, so along problems that satisfy (1) no law $T=C/\sqrt\mu$ holds for Gaussian weights as $\mu\to0$. If the constant in (2) varied little, a plot of $\log T$ against $\log(1/\mu)$ would have the slope $\frac12-\frac{q-1}{2\log(1/\mu)}$ near $\mu$, which is less than one half and falls with the degree at the same $\mu$. The theorem gives the order of $T$ and not this slope. In the experiment the constant still falls with $d$, and the slope is smaller than this: 0.44 from $d=32$ to $1024$ and 0.46 from there to $32768$, against 0.45 and 0.47 for a constant that does not vary.
- **Condition (1).** As $\gamma_{\max}\ge\mu^{1/q}$, it forces $\beta\le1/q$ and a largest variance that goes to zero with $\mu$. Equal variances $1/d$ have $\beta=1/q$. If $\gamma_j$ is proportional to $j^{-\alpha}$ and the target is on fixed directions, it holds for $0<\alpha\le1$ and every $\beta<1/q$ once $d$ is large, and fails for $\alpha>1$. It also fails for small $\mu$ if the covariance is fixed and only the target changes, as in the plots of [[karkada2026predicting]] ([[The time a network needs to learn one Hermite polynomial follows the inverse square root of its kernel eigenvalue]]). So the theorem does not contradict the slope that is drawn there. In that case the proof still gives the left side of (2), for targets with $8\log(1/\mu)\max_{i\in\mathcal{S}}\gamma_i\le1$, since Step 2 uses (1) only for this.
- **Against the reduced model.** The model of [[turnbull2026feature]] has one weight for each direction and gives $T=C/\sqrt\mu$ ([[A reduced model of a two-layer network gives the time to learn a Hermite polynomial as an integral over the output weight]]). The theorem shows that for products of directions, along problems that satisfy (1), the ratio of the two times has no bound. The authors saw a network learn a sum of two squares, $z_1^2+z_2^2-2$, earlier than the model says, with a small part of the units ahead of the rest. Their networks have Gaussian input weights and zero output weights as here, and their learning rates are those of the mean-field flow. But their input weights have the variance $1/d$, and their target is not a product, so the theorem does not cover this run.
- **The check.** The experiment follows the exact flow for $q=2$ and $\gamma_j=1/d$, with the Gaussian law of the sizes on a grid and with random signs for the weights on the other coordinates. In units of $1/(\lvert g_2\rvert\sqrt\mu)$, with Gaussian output weights, the overlap reaches $\frac12$ at the times 1.15, 0.74 and 0.55 for $d=32$, $1024$ and $32768$. Times $\sqrt{\log(1/\mu)}$ these are 3.02, 2.75 and 2.53. With zero output weights and one more dimension, $d=2^{20}$, the products are 3.93, 3.50, 3.19 and 2.98. They still fall by a sixth or more over this range, and a fit to these times would give a power of the logarithm of about 0.7 and not $\frac12$. So the check shows that $\sqrt\mu\,T$ falls, and is consistent with (2), whose two constants may differ, but it does not measure the exponent.
- **What it does not cover.** The constant. The time at which the risk itself is small: $T_\vartheta$ is a time of the overlap, and the proof does not bound the part of $f_t$ orthogonal to $f^\star$ then. Finite width: a network of $m$ units has no unit beyond a size of about $\sqrt{2\log m}$, so the logarithm of the smaller one of $m$ and a power of $1/\mu$ should decide. Unbounded activations such as the ReLU.
- **Earlier work.** That the units with the best start learn first, and that this divides the time by a power of a logarithm, is known for finite width. [[ren2025emergence]] prove for stochastic gradient descent on a sum of even functions of single directions, with isotropic inputs, that a direction is learned at a time set by the unit that has the largest overlap with it at the start ([[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights]]). This largest overlap grows with the logarithm of the width. A search of the literature on 22 December 2026 found no statement of (2), where the width is infinite and the logarithm is that of $1/\mu$.
