---
type: result
summary: "In a two-layer linear network on scalar inputs with labels zero, the curvature at which SGD ends has a limiting law as the width grows, unless the logarithms of the first growth factors are multiples of one number."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: curvature-after-spike
assumes: ["[[Two-layer linear network (definition)]]", "[[Scalar inputs with labels zero]]", "[[Squared loss]]", "[[One example per step drawn with fixed probabilities]]", "[[Curvature at the start above the stability threshold and below twice it]]", "[[Infinite-width limit]]"]
about: ["[[Catapult mechanism]]", "[[Loss spikes and training instability]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Train the [[Two-layer linear network (definition)|two-layer linear network]] of width $m$ on [[Scalar inputs with labels zero|scalar inputs with labels zero]], with the loss $\frac12f(x_i;\theta)^2$, by SGD on [[One example per step drawn with fixed probabilities|one example per step]]. Let $s_i=x_i^2$, let $\kappa_t$ be the curvature (the tangent kernel at the input 1), and follow the two numbers

$$u_t=\frac{\eta\,f(1;\theta_t)}{\sqrt m},\qquad \zeta_t=\eta\,\kappa_t=\frac{\eta}{m}\sum_{q=1}^m\bigl(a_q^2+w_q^2\bigr).$$

A step on an example with the square $s$ changes them by the closed recursion of [[gess2026large]]:

$$u_{t+1}=\bigl(1-\zeta_ts+s^2u_t^2\bigr)u_t,\qquad \zeta_{t+1}=\zeta_t-u_t^2\,s\,(4-\zeta_ts).\tag{1}$$

Let $G(\zeta)=\sum_i\nu_i\log\lvert1-\zeta s_i\rvert$ and suppose the following of the start $\zeta_0$.

1. There are at least two different values among the $s_i$, and $0<\zeta_0s_i<4$ and $\zeta_0s_i\neq1$ for all $i$. (An input that is zero changes nothing when it is drawn and can be left out.)
2. $G(\zeta_0)>0$, and $G$ has exactly one zero $\zeta_{\mathrm{c}}$ in $(0,\zeta_0)$.
3. $(\zeta_0s_i-2)^2<\zeta_{\mathrm{c}}s_i$ for every $i$ with $\zeta_0s_i>1$.

Then $\zeta_t$ falls to a limit $\zeta_\infty$, and as $u_0\to0$ at this $\zeta_0$, which is what happens to a fixed output and a fixed curvature at the start as $m\to\infty$:

- **A limiting law.** If the numbers $\log\lvert1-\zeta_0s_i\rvert$ are not all integer multiples of one number, the law of $\zeta_\infty$ converges to a law on $(-\infty,\zeta_{\mathrm{c}})$, which does not depend on how $u_0$ goes to zero.
- **The other case.** If they are all integer multiples of a number, and $\omega>0$ is the largest one, the law of $\zeta_\infty$ converges along every sequence $\lvert u_0\rvert=\alpha\,\mathrm{e}^{-k\omega}$, $k=1,2,\dots$, with $\alpha>0$ fixed. The limit may depend on $\alpha$.

> [!notation]
> - $\kappa_t$ — the curvature after $t$ steps.
> - $s_i$ — the square of the input $x_i$; $s$ without an index is the square of the input that a step draws.
> - $u_t$ — the output at the input 1 in units in which the recursion has no other constants.
> - $\zeta_t$ — the learning rate times the curvature. $\zeta_\infty$ is its limit.
> - $G$ — the mean logarithm of the factor by which a step multiplies a small output.
> - $\zeta_{\mathrm{c}}$ — the critical value of $\zeta$, at which $G$ is zero.
> - $\omega$ — the largest number of which all $\log\lvert1-\zeta_0s_i\rvert$ are integer multiples, if there is one.
> - $\alpha$ — a fixed positive number.

## Proof

$C$ is a constant that may change from line to line and depends on the $s_i$, the $\nu_i$ and $\zeta_0$ only. The recursion does not change if $u_t$ changes its sign, so only $\lvert u_t\rvert$ matters. By the inequality between the means, $\lvert u_t\rvert\le\zeta_t/2$. By condition 1, $u_t^2/C\le\zeta_t-\zeta_{t+1}\le Cu_t^2$, so $\zeta_t$ falls to a limit $\zeta_\infty\ge0$, $\sum_tu_t^2\le C$ and $u_t\to0$. Condition 2 gives $G<0$ on $(0,\zeta_{\mathrm{c}})$, because $G<0$ near 0, and $G>0$ on $(\zeta_{\mathrm{c}},\zeta_0]$.

**Step 1: the end is below the critical value.** *From every start with $u_0\ne0$ and $\zeta_0$ at most the one of the theorem, $\zeta_\infty<\zeta_{\mathrm{c}}$ almost surely.* Suppose first that $u_t\neq0$ for all $t$ and $\zeta_\infty\ge\zeta_{\mathrm{c}}$. Then $\zeta_t>\zeta_{\mathrm{c}}$ for all $t$. Since $G(\zeta_\infty)\ge0$, no $1-\zeta_\infty s_i$ is zero, and for large $t$

$$\log\lvert u_{t+1}\rvert-\log\lvert u_t\rvert=\log\lvert1-\zeta_ts\rvert+O(u_t^2),$$

where the errors have a finite sum. The conditional mean of the first term is $G(\zeta_t)>0$. So $\log\lvert u_t\rvert$ is, up to a convergent sum, a martingale with bounded steps plus an increasing sequence. If the variance of $\log\lvert1-\zeta_\infty s\rvert$ is positive, the upper limit of the martingale is $+\infty$. If the variance is zero, all $\lvert1-\zeta_\infty s_i\rvert$ are equal to one number, which is larger than one: it is at least one because $G(\zeta_\infty)\ge0$, and if it were one, all $s_i$ would be $2/\zeta_\infty$, against condition 1. Then $\log\lvert u_t\rvert$ grows linearly. Both contradict $u_t\to0$. Now suppose that $u_t\ne0$ and $u_{t+1}=0$. Then $\zeta_\infty=\zeta_{t+1}$, the example drawn has $s^2u_t^2=\zeta_ts-1$, and (1) gives

$$\zeta_{t+1}=\zeta_t-\frac{(\zeta_ts-1)(4-\zeta_ts)}{s}=\frac{(\zeta_ts-2)^2}{s}.$$

Here $1\le\zeta_ts\le\zeta_0s$, so $(\zeta_ts-2)^2\le\max\{1,(\zeta_0s-2)^2\}$. This is below $\zeta_{\mathrm{c}}s$: the second entry by condition 3, and the first because $\zeta_{\mathrm{c}}s\le1<\zeta_0s$ would put the point $1/s$, at which $G=-\infty$, into $[\zeta_{\mathrm{c}},\zeta_0)$.

**Step 2: the law of the end depends continuously on the start.** *Let $F$ be a bounded Lipschitz function. The function $g(u,\zeta)=\mathbb{E}[F(\zeta_\infty)]$ of the start $(u,\zeta)$ is continuous on the set of all starts with $0<\lvert u\rvert\le\zeta/2$ and $\zeta\le\zeta_0$.* Fix a start and a number $\varepsilon>0$. By Step 1 there is a number $\gamma>0$ such that, up to an event of probability $\varepsilon$, either $\zeta_\infty<\varepsilon$ or $\zeta_\infty\in[2\gamma,\zeta_{\mathrm{c}}-2\gamma]$, with $2\gamma<\varepsilon$. On the interval $\mathcal{I}=[\gamma/2,\zeta_{\mathrm{c}}-\gamma]$, $G$ is negative. As $\beta$ falls to zero, $(\mathbb{E}\lvert1-\zeta s\rvert^\beta-1)/\beta$ falls to $G(\zeta)$, so by compactness and continuity there are $\beta\in(0,2)$, $\mu\in(0,1)$ and $\chi<1$ with $\mathbb{E}\lvert1-\zeta s+s^2u^2\rvert^\beta\le\chi$ for $\zeta\in\mathcal{I}$ and $\lvert u\rvert\le\mu$. Therefore, from a state with $\zeta\in[\gamma,\zeta_{\mathrm{c}}-\gamma]$ and $\lvert u\rvert\le\mu$, the sum of $\lvert u_t\rvert^\beta$ until $\lvert u_t\rvert>\mu$ or $\zeta_t<\gamma/2$ has a mean of at most $\lvert u\rvert^\beta/(1-\chi)$, and the probability that $\lvert u_t\rvert$ ever exceeds $\mu$ before is at most $(\lvert u\rvert/\mu)^\beta$. Since $u_t^2\le\lvert u_t\rvert^\beta$ there, the whole later fall of $\zeta$ is at most $\varepsilon$ with a probability that tends to one as $u\to0$, uniformly over these states. So there is a level $r>0$ such that from every state with $\zeta\in[\gamma,\zeta_{\mathrm{c}}-\gamma]$ and $\lvert u\rvert\le r$ the later fall exceeds $\varepsilon$ with a probability of at most $\varepsilon$. Now take $N$ so large that, up to an event of probability $2\varepsilon$, the path from the fixed start has either $\zeta_N<\varepsilon$, or $\zeta_N\in[2\gamma,\zeta_{\mathrm{c}}-3\gamma/2]$ and $\lvert u_N\rvert\le r/2$, where $u_N$ may be zero. The first $N$ steps are a continuous function of the start for each of the finitely many sequences of examples. So a start close enough to the fixed one, with the same examples, has a state after $N$ steps that is as close as we like, and its end differs from that of the fixed start by at most $3\varepsilon$, up to an event of probability $5\varepsilon$. This is the claim.

**Step 3: the first part is a random walk.** Let $Y_t=\log\lvert u_0\rvert+\sum\log\lvert1-\zeta_0s\rvert$, the sum over the examples of the first $t$ steps. *There is $\rho_0>0$ such that for $\lvert u_0\rvert<\rho\le\rho_0$, and $\tau$ the first time with $\lvert u_t\rvert\ge\rho$: up to an event of probability $C\rho$, $\tau$ is finite, $\zeta_0-\zeta_\tau\le\rho$ and $\bigl\lvert\log\lvert u_t\rvert-Y_t\bigr\rvert\le\rho$ for all $t\le\tau$.* Since $G(\zeta_0)>0$ and no $1-\zeta_0s_i$ is zero, there are $\beta>0$, $\mu>0$ and $\chi<1$ with $\mathbb{E}\lvert1-\zeta s+s^2u^2\rvert^{-\beta}\le\chi$ whenever $\zeta_0-\zeta\le\mu$ and $\lvert u\rvert\le\mu$. Let $\tau'$ be the first time with $\lvert u_t\rvert\ge\rho$ or $\zeta_0-\zeta_t>\mu$. By Markov's inequality for $\lvert u_t\rvert^{-\beta}$, after a visit of $\lvert u_t\rvert$ to $[r,2r)$ the mean number of later times before $\tau'$ with $\lvert u_t\rvert<2r$ is at most $2^\beta/(1-\chi)$, for every $r>0$. So the mean number of visits to each such interval is at most $C$, and summing over the intervals $[2^{-j-1}\rho,2^{-j}\rho)$ gives

$$\mathbb{E}\sum_{t<\tau'}u_t^2\le C\rho^2,\qquad \mathbb{E}\sum_{t<\tau'}u_t^2(\tau'-t)\le C\,\mathbb{E}\sum_{t<\tau'}u_t^2\Bigl(1+\log\frac{\rho}{\lvert u_t\rvert}\Bigr)\le C\rho^2 .\tag{2}$$

As $\zeta_0-\zeta_t\le C\sum_{j<t}u_j^2$, the first bound shows that $\zeta_0-\zeta_{\tau'}\le\rho$ and $\tau'=\tau$ up to an event of probability $C\rho$. As long as $\zeta_0-\zeta_t\le\mu$, one step changes the difference $\log\lvert u_t\rvert-Y_t$ by at most $C(\zeta_0-\zeta_t+u_t^2)$. The sum of these numbers over $t<\tau'$ is at most $C$ times the second sum in (2), so by Markov's inequality it is at most $\rho$ up to an event of probability $C\rho$.

**Step 4: two small starts meet.** *Let the $\log\lvert1-\zeta_0s_i\rvert$ not all be integer multiples of one number. For every $\rho\le\rho_0$, two chains from $(u_0,\zeta_0)$ and $(u_0',\zeta_0)$ with $u_0,u_0'$ small enough can be defined together so that, up to an event of probability $C\rho$, their states $(u,\zeta)$ and $(u',\zeta')$ at the first times at which $\lvert u\rvert\ge\rho$ and $\lvert u'\rvert\ge\rho$ satisfy $\bigl\lvert\log\lvert u/u'\rvert\bigr\rvert\le3\rho$ and $\zeta,\zeta'\in[\zeta_0-\rho,\zeta_0]$.* The walk $Y_t$ has a positive mean step. The values at which it exceeds all earlier ones form a renewal process whose steps are not all multiples of one number. By the renewal theorem, as $u_0\to0$ the overshoot of $Y_t$ over the level $\log\rho$ converges in law to a limit that does not depend on $\rho$, and the probability that one of these values lies in $[\log\rho-\rho,\log\rho+\rho]$ has an upper limit of at most $C\rho$. If none does, and the event of Step 3 holds, then $\lvert u_t\rvert$ passes $\rho$ at the same step at which $Y_t$ passes $\log\rho$, and $\log\lvert u_\tau\rvert$ is within $\rho$ of the value of $Y$. Two walks whose overshoots are nearly equal in law can be defined together so that the overshoots differ by at most $\rho$, up to an event of probability $\rho$.

**Step 5: they stay together up to a fixed size.** Let both chains of Step 4 go on with the same examples from the states where they met, and count the steps from there. Let $\rho_1\in(\rho,\rho_0]$, let $\tau_1$ be the first time at which the first chain has $\lvert u\rvert\ge\rho_1$, let $D_t$ be the difference of the two values of $\zeta$ and $\Delta_t$ that of the two values of $\log\lvert u\rvert$, both in absolute value. By the first bound in (2), whose proof only uses that $\zeta_0-\zeta\le\mu$ at the start, the first chain has $\zeta_0-\zeta_t\le2\rho_1$ for $t\le\tau_1$, up to an event of probability $C\rho_1$. On this event, and as long as $D_t+\Delta_t\le\sqrt\rho$, both chains have $\zeta$ near $\zeta_0$ and a small output, so the factors by which they multiply their outputs stay away from zero, and (1) gives

$$D_{t+1}\le D_t+Cu_t^2(D_t+\Delta_t),\qquad \Delta_{t+1}\le\Delta_t+C(D_t+u_t^2\Delta_t).$$

Start from $D_0\le\rho$ and $\Delta_0\le3\rho$, insert the first bound, summed, into the second, and let $Q$ be the largest value of $D_t+\Delta_t$ up to $\tau_1$, or up to the first time at which it exceeds $\sqrt\rho$ if that comes first. Then

$$Q\le C\rho(1+\tau_1)+C\,Q\sum_{t<\tau_1}u_t^2(\tau_1-t).$$

By (2), with $\rho_1$ in place of $\rho$, the last sum is at most $\rho_1$ up to an event of probability $C\rho_1$. The mean of $\tau_1$ is at most $C(1+\log(\rho_1/\rho))$. So for $\rho_1$ small and fixed, and $\rho$ small enough, $Q\le\sqrt\rho$ up to an event of probability $C\rho_1$. Then $D_t+\Delta_t$ does not exceed $\sqrt\rho$ before $\tau_1$, and the bound holds up to $\tau_1$.

**Step 6: the end of the proof.** At time $\tau_1$ the first chain is, up to an event of probability $C\rho_1$, in the compact set of states with $\rho_1\le\lvert u\rvert\le C\rho_1$ and $\zeta_0-\zeta\le\rho_1$, and the second is as close to it as we like if $\rho$ is small. By Step 2, $g$ is uniformly continuous near this set. So the difference of $g(u_0,\zeta_0)$ and $g(u_0',\zeta_0)$ has an upper limit of at most $C\rho_1$ as $u_0,u_0'\to0$, first, and then $\rho\to0$. As $\rho_1$ is arbitrary, $g(u_0,\zeta_0)$ converges for every $F$. Since $0\le\zeta_\infty\le\zeta_0$, the law of $\zeta_\infty$ converges. By Step 1 and Step 2 the probability of $\zeta_\infty\ge\zeta_{\mathrm{c}}-\gamma$ is an upper semicontinuous function of the start that falls to zero with $\gamma$, so it does so uniformly on compact sets of starts, and the limiting law gives $(-\infty,\zeta_{\mathrm{c}})$ the mass one. In the second case of the theorem, the walk that starts at $\log\alpha-k\omega$ stays in the set of the sums of $\log\alpha$ and an integer multiple of $\omega$. The renewal theorem for such walks gives the convergence of the overshoot along the sequence for each $\rho$, and if $\rho$ is chosen so that $\log\rho$ has a distance of at least $\omega/4$ from this set, no value of the walk lies near $\log\rho$. Such $\rho$ are arbitrarily small, and the rest of the proof is the same. ∎

> [!notation]
> - $C$ — a constant that may change from line to line.
> - $F$ — a bounded Lipschitz function of the final value $\zeta_\infty$.
> - $g(u,\zeta)$ — the mean of $F(\zeta_\infty)$ for a start at $(u,\zeta)$.
> - $\varepsilon$ — a small positive number.
> - $\gamma$ — a distance to the ends of the interval $(0,\zeta_{\mathrm{c}})$.
> - $\mathcal{I}$ — the interval on which the output shrinks on average.
> - $\beta$ — a small positive exponent.
> - $\mu$ — a bound on $\lvert u\rvert$, and in Step 3 also on the change of $\zeta$.
> - $\chi$ — a number below one, by which a power of $\lvert u\rvert$ shrinks on average in a step: the power $\beta$ in Step 2 and $-\beta$ in Step 3.
> - $\rho$ — a small level that $\lvert u_t\rvert$ passes. $\rho_0$ is the largest level allowed, and $\rho_1$ is a level above $\rho$.
> - $N$ — a number of steps.
> - $Y_t$ — the random walk that $\log\lvert u_t\rvert$ would be if $\zeta$ did not change.
> - $\tau$ — the first time at which $\lvert u_t\rvert$ is at least $\rho$. $\tau'$ and $\tau_1$ are the times defined in Steps 3 and 5.
> - $r$ — a level of $\lvert u\rvert$, in Step 2 and in Step 3.
> - $D_t$ — the distance between the values of $\zeta$ in two chains.
> - $\Delta_t$ — the distance between the values of $\log\lvert u\rvert$.
> - $Q$ — the largest value of $D_t+\Delta_t$ up to a time defined in Step 5.
> - $z$ — in the remarks, the number $\zeta_0s_i$ for one $i$.
> - $e_m$ — in the remarks, the difference of the curvature at the start from its mean, times the learning rate, for random weights and the width $m$.

## Remarks

- **What it says about width.** In the infinite-width limit at a fixed number of steps the curvature does not move at all. After the spike it has moved by an amount of order one, and in the experiment that amount stays random however small $u_0$ is. That the limiting law is not concentrated at one point is not proved here. The randomness is mostly that of the examples drawn while the output is large. Where the walk lands when it passes a given level adds to it, and is what makes the limit depend on $\alpha$ in the second case.
- **The second case occurs.** For the squares 1 and 2, with probabilities 0.3 and 0.7, and $\zeta_0=1.5$, every step with a small output multiplies it by $-2$ or $-\frac12$. The experiment starts from two values of $u_0$ that differ by the factor $\sqrt2$ and from two that differ by the factor 2. In the first pair the largest distance between the distribution functions of $\zeta_\infty$ is 0.19. In the second it is 0.02, which is the size of the sampling error with 8000 runs each. So the limit does depend on $\alpha$ there, by the experiment and not by a proof. For the squares 1 and 1.69, equally likely, from $\zeta_0=2.1$, the distance is 0.02 for both pairs.
- **The starts are far smaller than those of real networks.** The theorem gives no rate, and the convergence can be slow. The experiment starts at $u_0=10^{-9}$, which stands for a width of about $10^{18}(\eta f(1;\theta_0))^2$. For the squares 1 and 1.69 it also starts at $u_0=0.02$ and at $0.02/\sqrt2$, widths that differ by a factor of two near $2500\,(\eta f(1;\theta_0))^2$. The distance between these two laws is 0.16.
- **The conditions.** The first is the range of [[gess2026large]], in which the curvature can only fall. The third makes sure that a step that sends the output to exactly zero leaves $\zeta$ below $\zeta_{\mathrm{c}}$. It can fail only if $\zeta_0s_i>(9+\sqrt{17})/4\approx3.28$ for some $i$: as $G(\zeta_{\mathrm{c}})=0$, some $\zeta_{\mathrm{c}}s_j$ is at least 2, so $\zeta_{\mathrm{c}}>\zeta_0/2$, and $(z-2)^2>z/2$ with $z=\zeta_0s_i\ge1$ needs $z>(9+\sqrt{17})/4$. It is a condition of the proof. Whether it can be dropped for inputs of at least two sizes is not known. For inputs of one size it cannot: from $\zeta_0s=3.9$ there is an $\alpha$ for which the deterministic path hits the output zero above $\zeta_{\mathrm{c}}$, and in a computation with 400 digits the final curvature along $\alpha\,\mathrm{e}^{-k\omega}$ had not settled by $k=33$.
- **Weights drawn at random.** The theorem keeps $\zeta_0$ the same for all widths. If the weights are drawn independently from a normal law, the curvature at the start differs from its mean by an amount $e_m$ of the order of $m^{-1/2}$. The first bullet still holds, because $\lvert e_m\rvert\log(1/\lvert u_0\rvert)\to0$: conditions 1 to 3 hold at all starts near $\zeta_0$, and in Step 3 each step of $Y_t$ changes by at most $C\lvert e_m\rvert$, while the mean number of steps is at most $C(1+\log(\rho/\lvert u_0\rvert))$.
- **What the law is.** The proof gives no formula for it. For inputs of nearly equal size there is one: [[After SGD's loss spike the curvature of a two-layer linear network lies below the critical value by a random amount with an explicit law]].
- **Earlier work.** [[gess2026large]] prove that in this setting a spike occurs with high probability when $G(\zeta_0)>0$, and that it lowers the curvature to at most some value below $\zeta_0/\eta$ ([[The sign of the mean log-factor decides whether SGD on a two-layer linear network spikes with high or with polynomially small probability]]). The random walk and the recursion are theirs, and for full-batch descent of [[lewkowycz2020large]]. The law of the final curvature is not in either.
