---
type: result
summary: "In a two-layer linear network on scalar inputs of nearly equal size with labels zero, SGD ends at a curvature below the critical one by a random amount with an explicit law, which is exponential for a start at the critical curvature."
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

$$u_t=\frac{\eta\,f(1;\theta_t)}{\sqrt m},\qquad \zeta_t=\eta\,\kappa_t .$$

A step on an example with the square $s$ changes them by the closed recursion of [[gess2026large]]:

$$u_{t+1}=\bigl(1-\zeta_ts+s^2u_t^2\bigr)u_t,\qquad \zeta_{t+1}=\zeta_t-u_t^2\,s\,(4-\zeta_ts).\tag{1}$$

Let the inputs have nearly the same size: $s_i=1+\varepsilon\xi_i$ with fixed numbers $\xi_i$ of mean zero and variance $\varsigma^2>0$ under the probabilities $\nu_i$ of the examples, and a small $\varepsilon>0$. Call $h=4\varepsilon^2\varsigma^2$ the noise scale. Close to 2 there is exactly one critical value $\zeta_{\mathrm{c}}$ at which a step leaves the logarithm of a small output unchanged on average:

$$\sum_i\nu_i\log\bigl\lvert1-\zeta_{\mathrm{c}}s_i\bigr\rvert=0,\qquad \zeta_{\mathrm{c}}=2+\frac h2+O(h^{3/2}).$$

Start $r\ge0$ noise scales above it, at $\zeta_0=\zeta_{\mathrm{c}}+rh$, with an output $u_0\ne0$. As soon as $h$ is small enough for this $r$ (it suffices that $\zeta_0s_i<4$ for all $i$), $\zeta_t$ falls to a limit $\zeta_\infty$. If $h\to0$ and $u_0/h\to0$ with $r$ fixed, then

$$\frac{\zeta_{\mathrm{c}}-\zeta_\infty}{h}\;\longrightarrow\;T\quad\text{in law},$$

where $T$ is a positive random variable whose law depends on $r$ only. For $\beta>0$

$$\mathbb{E}\,\mathrm{e}^{-\beta T}=\mathrm{e}^{\beta r}-\frac{\beta}{1+\beta}\,U_{\beta-\log(1+\beta)}(r),\tag{2}$$

where $U_\alpha$ is the continuous solution on $[0,\infty)$ of the renewal equation

$$U_\alpha(r)=1+\int_0^rU_\alpha(r-v)\Bigl(\alpha+\int_v^\infty\frac{\mathrm{e}^{-\tau}}{\tau}\,\mathrm{d}\tau\Bigr)\mathrm{d}v .$$

In particular:

- **From the critical curvature**, $r=0$, the drop $T$ has the exponential law with mean one.
- **The mean** is $\mathbb{E}\,T=U_0(r)-r$, which is $r+\frac43+o(1)$ for large $r$.
- **The spread** follows from $\mathbb{E}(T-1)^2=(1+r)^2$.

> [!notation]
> - $\kappa_t$ — the curvature after $t$ steps.
> - $s_i$ — the square of the input $x_i$; $s$ without an index is the square of the input that a step draws.
> - $u_t$ — the output at the input 1 in units in which the recursion has no other constants.
> - $\zeta_t$ — the learning rate times the curvature. $\zeta_\infty$ is its limit and $\zeta_{\mathrm{c}}$ its critical value.
> - $\varepsilon$ — the size of the differences between the $s_i$.
> - $\xi_i$ — the difference of $s_i$ from one, in units of $\varepsilon$.
> - $\varsigma^2$ — the variance of $\xi_i$ over the examples.
> - $h$ — the noise scale: four times the variance of $s_i$ over the examples.
> - $r$ — the distance of the start above the critical value, in noise scales.
> - $T$ — the distance of the end below the critical value, in noise scales, in the limit.
> - $U_\alpha$ — the solution of the renewal equation with the parameter $\alpha$.
> - $\alpha$ — the parameter of the renewal equation, a number that is at least zero. In Step 6 of the proof it is $\beta-\log(1+\beta)$.
> - $\beta$ — the argument of the Laplace transform.
> - $v$ — a variable of integration, and in the proof a value of $V_t$.
> - $\tau$ — a variable of integration, and in Step 6 a complex number.

## Proof

$C$ is a constant that may change from line to line. It may depend on $r$, the $\xi_i$ and the $\nu_i$, and on the parameters named, and never on $h$ or $u_0$. We may take $\lvert u_0\rvert\le h$ and $h$ small. Write $\mathbb{E}_t$ for the mean given the first $t$ steps. By the inequality between the means $\lvert u_t\rvert\le\zeta_t/2$. Only $\lvert u_t\rvert$ matters, and in place of $u_t$ and $\zeta_t$ we follow

$$Z_t=\frac{2u_t^2}{h^2},\qquad V_t=\frac{\zeta_{\mathrm{c}}-\zeta_t}{h}.$$

Then $V_0=-r$ and $Z_0\to0$. With $A_t=\zeta_ts-1-s^2u_t^2$, (1) reads

$$Z_{t+1}=Z_tA_t^2,\qquad V_{t+1}-V_t=\tfrac h2Z_t\,s(4-\zeta_ts),\qquad \tfrac h2Z_t\le V_{t+1}-V_t\le\tfrac{5h}2Z_t .\tag{3}$$

So $V_t$ increases. Since $\zeta_t\ge0$, it has a finite limit $V_\infty=(\zeta_{\mathrm{c}}-\zeta_\infty)/h$, and $Z_t\to0$.

**Step 1: one step.** Let $\mathcal{A}=\partial_v+(2-2v)\,\partial_z+2z\,\partial_z^2$. *Let $F(z,v)$ be a smooth function on $[0,\infty)\times\mathbb{R}$ that is zero for $v\ge b$ and whose partial derivatives of each order are at most $C\mathrm{e}^{-z/C}$ for $v\ge-r$. Then, for $V_t<b$,*

$$\bigl\lvert\mathbb{E}_tF(Z_{t+1},V_{t+1})-F(Z_t,V_t)-hZ_t\,\mathcal{A}F(Z_t,V_t)\bigr\rvert\le Ch^{3/2}\min(Z_t,1).\tag{4}$$

Put $\delta=\zeta_ts-2$. For $V_t\in[-r,b]$ we have $\zeta_t-2=\frac h2-hV_t+O(h^{3/2})$, so

$$\lvert\delta\rvert\le C\sqrt h,\qquad \mathbb{E}_t\delta=\tfrac h2-hV_t+O(h^{3/2}),\qquad \mathbb{E}_t\delta^2=h+O(h^{3/2}).\tag{5}$$

First let $Z_t\le h^{-1/2}$. Then $s^2u_t^2\le Ch^2Z_t\le Ch^{3/2}$. The number $D=A_t^2-1$ has the mean $2\mathbb{E}_t\delta+\mathbb{E}_t\delta^2+O(h^{3/2})=h(2-2V_t)+O(h^{3/2})$ and the second moment $4h+O(h^{3/2})$, and $\lvert D\rvert\le C\sqrt h$. By (3), $V_{t+1}-V_t=hZ_t(1+O(\sqrt h))$. Taylor's formula at $(Z_t,V_t)$, to the second order in the first and to the first order in the second variable, gives $hZ_t\mathcal{A}F$. What is left is at most

$$C\mathrm{e}^{-Z_t/(2C)}\Bigl(h^{3/2}(Z_t+Z_t^2+Z_t^3)+\sqrt h\,Z_t\cdot hZ_t+h^2Z_t^2\Bigr)\le Ch^{3/2}\min(Z_t,1).$$

If $Z_t>h^{-1/2}$, then $F$ and $\mathcal{A}F$ at $(Z_t,V_t)$ are smaller than every power of $h$. If also $Z_t\le h^{-3/2}$, then $u_t^2\le\sqrt h$ and $A_t^2\ge\frac12$, so $F(Z_{t+1},V_{t+1})$ is as small. If $Z_t>h^{-3/2}$, then $V_{t+1}>b$ by (3), and $F(Z_{t+1},V_{t+1})=0$. This proves (4).

Every $t$ with $V_t<b$, except the last one, has $\frac h2Z_t\le V_{t+1}-V_t$ with $V_{t+1}<b$. So the sum of $h\min(Z_t,1)$ over $V_t<b$ is at most $2(b+r)+h$. Since $F(Z_t,V_t)\to F(0,V_\infty)$, adding up (4) from a time $t_0$, which may be a stopping time, gives

$$\mathbb{E}F(0,V_\infty)=\mathbb{E}F(Z_{t_0},V_{t_0})+\mathbb{E}\sum_{t\ge t_0}hZ_t\,\mathcal{A}F(Z_t,V_t)+O(\sqrt h).\tag{6}$$

Since (4) is about means given the past, (6) also holds when all the means are taken over an event that is known at the time $t_0$ and on which $t_0<\infty$.

**Step 2: small outputs below the critical curvature.** *For $\gamma\in(0,\frac12)$ and $b>2\gamma$ there is $C$ with*

$$\mathbb{E}\sum_{t:\,2\gamma\le V_t<b}hZ_t^\gamma\le C.\tag{7}$$

For $V_t\in[-r,b]$, $-(1-\zeta_ts/2)^2\le A_t\le\zeta_ts-1$, because $0\le s^2u_t^2\le s^2\zeta_t^2/4$, so $A_t^2\le(\zeta_ts-1)^2=(1+\delta)^2$. By (5)

$$\mathbb{E}_t(1+\delta)^{2\gamma}=1+2\gamma\Bigl(\tfrac h2-hV_t\Bigr)+\gamma(2\gamma-1)h+O(h^{3/2})=1+2\gamma(\gamma-V_t)h+O(h^{3/2}).\tag{8}$$

So $\mathbb{E}_tZ_{t+1}^\gamma\le(1-\gamma^2h)Z_t^\gamma$ if $2\gamma\le V_t<b$, and the left side of (7) is at most $\gamma^{-2}\,\mathbb{E}[Z_{t_1}^\gamma;V_{t_1}<b]$ with $t_1$ the first time at which $V_t\ge2\gamma$. To bound this, let $t_2$ be the first time with $V_t\ge2\gamma$ or $Z_t\ge1/h$. Before $t_1$, $\mathbb{E}_tZ_{t+1}\le(1+Ch)Z_t$. The sum of $hZ_t$ over $t<t_2$ is at most $2(2\gamma+r)+1$, since $hZ_t<1$ for the last of these times. Hence $\mathbb{E}Z_{t_2}\le C$, where $Z_{t_2}$ counts as zero if $t_2=\infty$, and so $\mathbb{P}(Z_{t_2}\ge1/h)\le Ch$. If $t_2\ne t_1$, this event occurs. On it, if $V_{t_1}<b$, (3) gives $hZ_t\le C$ for $t<t_1$ and $Z_{t_1}\le C/h$. So $\mathbb{E}[Z_{t_1}^\gamma;V_{t_1}<b]\le\mathbb{E}Z_{t_2}^\gamma+Ch\,(C/h)^\gamma\le C$.

**Step 3: test functions.** For $c>0$ let

$$\psi_c(z,v)=(c-v)^{c-1}\,\mathrm{e}^{v}\exp\Bigl(-\frac{z}{2(c-v)}\Bigr),\qquad v<c .$$

Then $\mathcal{A}\psi_c=0$: divided by $\psi_c$, the three terms are

$$\Bigl(-\frac{c-1}{c-v}+1-\frac{z}{2(c-v)^2}\Bigr)-\frac{1-v}{c-v}+\frac{z}{2(c-v)^2}=0 .$$

Let $0<a<1<b$, let $\omega$ be a smooth function that is zero outside $[a,b]$, and let $\chi$ be a smooth nondecreasing function that is 0 on $(-\infty,1]$ and 1 on $[2,\infty)$. For small $\delta_0>0$ put

$$F(z,v)=\int\omega(c)\,\chi\Bigl(\frac{c-v}{\delta_0}\Bigr)\psi_c(z,v)\,\mathrm{d}c .$$

This function satisfies the conditions of Step 1. As $\mathcal{A}\psi_c=0$, only the derivative of $\chi$ remains in $\mathcal{A}F$. It is at most $C/\delta_0$ and lives on $\delta_0\le c-v\le2\delta_0$, where $\psi_c\le C\delta_0^{a-1}\mathrm{e}^{-z/(4\delta_0)}$. So, with $\gamma=a/4$,

$$\lvert\mathcal{A}F(z,v)\rvert\le C\delta_0^{a-1}\mathrm{e}^{-z/(4\delta_0)}\le C\delta_0^{a-1}\Bigl(\frac{\delta_0}{z}\Bigr)^{1-\gamma}\quad\text{for }2\gamma\le v<b,$$

and $\mathcal{A}F=0$ for all other $v$. By (6) with $t_0=0$ and (7), with a $C$ that does not depend on $\delta_0$ in the first term,

$$\bigl\lvert\mathbb{E}F(0,V_\infty)-F(Z_0,-r)\bigr\rvert\le C\delta_0^{3a/4}+C_{\delta_0}\sqrt h .\tag{9}$$

**Step 4: an equation for the limit.** Every sequence $h\to0$ has a subsequence along which $V_\infty$ converges in law to some $T$ with values in $[-r,\infty]$. The function $F(0,\cdot)$ is continuous and zero from $b$ on. Pass to the limit in (9), first $h\to0$ and then $\delta_0\to0$, where $F(0,v)$ converges uniformly because $\int_0^{2\delta_0}v^{a-1}\,\mathrm{d}v\to0$. The result is, with $(\cdot)_+$ the positive part and the convention that the bracket is zero for $T\ge c$,

$$\int\omega(c)\,\mathbb{E}\bigl[(c-T)_+^{c-1}\exp(T)\bigr]\,\mathrm{d}c=\int\omega(c)\,(c+r)^{c-1}\mathrm{e}^{-r}\,\mathrm{d}c .$$

As $\omega$, $a$ and $b$ are arbitrary, for almost every $c>0$

$$\mathbb{E}\bigl[(c-T)_+^{c-1}\exp(T)\bigr]=(c+r)^{c-1}\mathrm{e}^{-r}.\tag{10}$$

**Step 5: the limit is positive.** This is needed, because at $r=0$ the constant $T=0$ also solves (10).

*The chain passes the critical value.* Almost surely $V_t\ge0$ for some $t$. Otherwise $\zeta_t>\zeta_{\mathrm{c}}$ for all $t$, and $\log\lvert u_{t+1}\rvert-\log\lvert u_t\rvert=\log(\zeta_ts-1)+O(u_t^2)$, where the errors have a finite sum by (3) and the conditional mean of the first term is positive. Then $\log\lvert u_t\rvert$ is, up to a convergent sum, the sum of an increasing sequence and a martingale with bounded steps whose conditional variances do not go to zero. The upper limit of such a martingale is $+\infty$, which contradicts $u_t\to0$. Let $t_0$ be the first time with $V_t\ge0$.

*An exact exponent.* For $V\in[0,1]$ and $\zeta=\zeta_{\mathrm{c}}-hV$ consider $(\mathbb{E}(\zeta s-1)^{2\vartheta}-1)/(\vartheta h)$ for $\vartheta\in[0,2]$, with the value $2\,\mathbb{E}\log(\zeta s-1)/h$ at $\vartheta=0$. As in (8) this is $2\vartheta-2V+O(\sqrt h)$, and its first derivatives are those of $2\vartheta-2V$ up to $O(\sqrt h)$. At $\vartheta=V=0$ it is zero. So for small $h$ it has exactly one zero $\vartheta(V)$ for each $V$, with $\vartheta(0)=0$ and a slope between $\frac12$ and 2. Let $M_t=Z_t^{\vartheta(V_t)}$.

*The process $M_t$ hardly falls.* Let $0<a\le\frac14$. From here to the end of this step $C$ does not depend on $a$, and a constant that does is written $C_a$. Let $t_3$ be the first time $t\ge t_0$ with $V_t\ge a$ or $Z_t\ge1$. For $t_0\le t<t_3$, $A_t=(\zeta_ts-1)(1+O(h^2Z_t))$, so $\mathbb{E}_tZ_{t+1}^{\vartheta(V_t)}\ge M_t-ChZ_t$. The exponent then grows by at most $2(V_{t+1}-V_t)\le5hZ_t$, and $\lvert\log Z_{t+1}\rvert\le\lvert\log Z_t\rvert+1$. Hence

$$\mathbb{E}_tM_{t+1}\ge M_t-C\,hZ_t\bigl(1+\lvert\log Z_t\rvert\bigr).\tag{11}$$

The sum of $hZ_t$ over $t_0\le t<t_3$ is at most $2a+h$ by (3). By (8) with $\gamma=\frac12$, $\mathbb{E}_tZ_{t+1}^{1/2}\ge(1+\frac h8)Z_t^{1/2}$ for these $t$, so the sum of $hZ_t^{1/2}$ over them has a mean of at most 16. As $z(1+\lvert\log z\rvert)^2\le Cz^{1/2}$ for $z\le1$, the Cauchy–Schwarz inequality gives

$$\mathbb{E}\sum_{t_0\le t<t_3}hZ_t\bigl(1+\lvert\log Z_t\rvert\bigr)\le C\sqrt{a+h}.$$

At the start of this stretch, if $Z_{t_0}<1$, then $M_{t_0}\ge1-Ch$. For $r=0$ it is one, because $\vartheta(0)=0$. For $r>0$, $V_{t_0}\le\frac{5h}2Z_{t_0-1}$. Since $V_{t_0}<a$ (otherwise $t_3=t_0$ and there is nothing to show), (3) bounds $hZ_{t_0-1}$, so $u_{t_0-1}$ is small, $Z_{t_0-1}\le2Z_{t_0}$, and the exponent is at most $10hZ_{t_0}$. If $t_3=\infty$, then $M_t\to0$, because $Z_t\to0$ and the exponent tends to $\vartheta(V_\infty)>0$. If $t_3<\infty$, then $M_{t_3}\le1+C\sqrt h$. Adding up (11) therefore gives $\mathbb{P}(t_3=\infty)\le C\sqrt{a+h}+C\sqrt h$.

*From an output of order one the curvature moves.* Let $Z_{t_3}\ge1$ and $V_{t_3}<a$. Use (6) from $t_3$ with $F(z,v)=\psi_{2a}(z,v)$ times a smooth nonincreasing function of $v$ that is 1 for $v\le a$ and 0 for $v\ge\frac32a$. Here $\mathcal{A}F\le0$. For $0\le v\le a$, $F(0,v)\ge(2a)^{2a-1}$, and for $z\ge1$ and $0\le v<a$, $F(z,v)\le a^{2a-1}\mathrm{e}^{a}\mathrm{e}^{-1/(4a)}$. So the probability that $V_\infty\le a$ after such a time is at most $4\mathrm{e}^{-1/(4a)}+C_a\sqrt h$.

Together, $\mathbb{P}(V_\infty<a)\le C\sqrt{a+h}+C\sqrt h+4\mathrm{e}^{-1/(4a)}+C_a\sqrt h$. With $h\to0$, $\mathbb{P}(T<a)\le C\sqrt a+4\mathrm{e}^{-1/(4a)}$. This goes to zero with $a$, so $T>0$ almost surely.

**Step 6: solving the equation.** Let $\beta>0$ and $\alpha=\beta-\log(1+\beta)>0$. For real $v$ let

$$J(v)=\int_{\max(v,0)}^\infty\frac{(c-v)^{c-1}}{\Gamma(c)}\,\mathrm{e}^{-c(1+\alpha)}\,\mathrm{d}c .$$

We show that

$$J(v)=\frac{1+\beta}{\beta}\,\mathrm{e}^{-(1+\beta)v}\ \text{ for }v>0,\qquad J(-r)=\frac{1+\beta}{\beta}\,\mathrm{e}^{(1+\beta)r}-\mathrm{e}^{r}\,U_\alpha(r)\ \text{ for }r\ge0.\tag{12}$$

Multiply (10) by $\mathrm{e}^{-c(1+\alpha)}/\Gamma(c)$ and integrate over $c$. This gives $\mathbb{E}[\exp(T)J(T)]=\mathrm{e}^{-r}J(-r)$, where $T=\infty$ counts as zero, and by (12), since $T>0$, this is (2). In (2) let $\beta\to0$: the right side tends to one, so $T$ is finite. A Laplace transform determines the law, so all subsequences have the same limit, and the convergence is proved.

Formula (12) is a case of a known one, as the remarks say. Here is a direct proof. Let $J_2(v)$ be the same integral with $(c-v)^{c+1}/\Gamma(c+2)$ in place of $(c-v)^{c-1}/\Gamma(c)$. Its second derivative is $J$, for $v>0$ and for $v<0$. For $\tau$ on a vertical line $\operatorname{Re}\tau=\varrho>0$ and $c\ge0$

$$\frac{(c-v)_+^{c+1}}{\Gamma(c+2)}=\frac1{2\pi\mathrm{i}}\int_{\operatorname{Re}\tau=\varrho}\mathrm{e}^{(c-v)\tau}\,\tau^{-c-2}\,\mathrm{d}\tau .$$

Take $1<\varrho<1+\beta$. On this line $\operatorname{Re}(\tau-\log \tau)\le\varrho-\log\varrho<1+\alpha$, so the integrals over $c$ and $\tau$ can be exchanged, and

$$J_2(v)=\frac1{2\pi\mathrm{i}}\int_{\operatorname{Re}\tau=\varrho}\frac{\mathrm{e}^{-v\tau}\,\tau^{-2}}{1+\alpha-\tau+\log \tau}\,\mathrm{d}\tau .$$

In the half plane $\operatorname{Re}\tau>1$ the function $\tau-\log \tau$ is injective, because its derivative has a positive real part. So the denominator has the only zero $\tau=1+\beta$ there, and the residue of the integrand at it is $-\frac{1+\beta}{\beta}(1+\beta)^{-2}\mathrm{e}^{-(1+\beta)v}$. For $v>0$ close the contour on the right: $J_2(v)$ is minus this residue, and two derivatives give the first part of (12). For $v=-r<0$ move the line to the right of $1+\beta$. This adds minus the residue as before, and what remains is minus the inverse Laplace transform, at $r$, of $\tau^{-2}/(\tau-1-\alpha-\log \tau)$. The renewal equation and $\int_0^\infty\mathrm{e}^{-\varrho v}\int_v^\infty\frac{\mathrm{e}^{-\tau}}\tau\,\mathrm{d}\tau\,\mathrm{d}v=\frac{\log(1+\varrho)}\varrho$ show that $U_\alpha$ has the Laplace transform $1/(\varrho-\alpha-\log(1+\varrho))$ for $\operatorname{Re}\varrho>\beta$. So $\mathrm{e}^{r}U_\alpha(r)$ has the transform $1/(\tau-1-\alpha-\log \tau)$, and two derivatives in $r$ give the second part of (12) for $r>0$. For $r=0$ it follows by continuity.

**Step 7: the consequences.** For $r=0$, $U_\alpha(0)=1$ and (2) is $1-\frac{\beta}{1+\beta}=\frac1{1+\beta}$. For small $\beta$, $\beta-\log(1+\beta)=O(\beta^2)$, so (2) is

$$1+\beta\bigl(r-U_0(r)\bigr)+\beta^2\Bigl(\frac{r^2}2+U_0(r)\Bigr)+O(\beta^3).$$

This gives $\mathbb{E}T=U_0(r)-r$ and $\mathbb{E}T^2=r^2+2U_0(r)$, and so $\mathbb{E}(T-1)^2=(1+r)^2$. The kernel of the equation for $U_0$ is the density $\int_v^\infty\mathrm{e}^{-\tau}\tau^{-1}\mathrm{d}\tau$, which has the mass 1, the mean $\frac12$ and the second moment $\frac23$. So $U_0$ is the renewal function of this density, and $U_0(r)=2r+\frac{2/3}{2\cdot(1/2)^2}+o(1)=2r+\frac43+o(1)$. ∎

> [!notation]
> - $C$ — a constant that may change from line to line. $C_a$ and $C_{\delta_0}$ depend also on the number in the index.
> - $Z_t$ — the squared output in units in which it is of order one during the spike.
> - $V_t$ — the distance of $\zeta_t$ below the critical value in noise scales, with the limit $V_\infty$.
> - $A_t$ — minus the factor by which step $t$ multiplies the output.
> - $\mathcal{A}$ — the generator of the limiting process, with $V_t$ as its time.
> - $z$ — a value of $Z_t$.
> - $F(z,v)$ — a test function.
> - $\delta$ — the number $\zeta_ts-2$, and $\delta_0$ a small positive number.
> - $D$ — the relative change of $Z_t$ in one step.
> - $a$ — a number between 0 and 1, and $b$ a larger one.
> - $\gamma$ — a small positive exponent.
> - $c$ — the index of a family of test functions.
> - $\psi_c$ — a function that $\mathcal{A}$ sends to zero.
> - $\omega$ — a smooth function by which the index is averaged.
> - $\chi$ — a smooth step from 0 to 1.
> - $\vartheta$ — the exponent for which the mean of a power of the growth factor is one.
> - $M_t$ — the power $\vartheta(V_t)$ of $Z_t$.
> - $J$ — an integral over the index $c$, and $J_2$ one whose second derivative it is.
> - $\varrho$ — the real part of a line of integration, or the argument of a Laplace transform.
> - $\Gamma$ — the gamma function.
> - $\operatorname{Re}$ — the real part of a complex number.
> - $\mathcal{G}_c$ — in the remarks, a gamma process with the time $c$: it has independent increments, and its value at $c$ has the density $x^{c-1}\mathrm{e}^{-x}/\Gamma(c)$ at $x>0$.

## Remarks

- **The picture behind it.** With $V_t$ as the time, the squared output $Z_t$ turns into the solution of $\mathrm{d}Z=(2-2v)\,\mathrm{d}v+2\sqrt Z\,\mathrm{d}B_v$ with a Brownian motion $B$, a squared Bessel process whose dimension $2-2v$ falls as the curvature falls. It starts from zero at the time $-r$ and $T$ is the time at which it comes back to zero for the first time after the time 0. Such a process cannot return while its dimension is above two, which is above the critical curvature. The proof does not use this. It uses the functions $\psi_c$, whose values along that process are martingales.
- **An epidemic has the same limit.** The same limiting process describes the number of infected people in an epidemic just above its threshold whose infection rate fluctuates as white noise. There $r+T$ is the size of the outbreak in suitable units. For weak noise, which is large $r$, the variance that [[hindes2023outbreak]] find (Section IV, equations 16 and 17) becomes $4r/3$ in these units near the threshold, which agrees with the spread above. That paper gives no law for $r$ of order one.
- **The function $U_\alpha$ is known.** It is the $\alpha$-scale function of the process $c-\mathcal{G}_c$, and (12) is the general formula for the resolvent density of such a process ([[kuznetsov2011theory]], Theorem 2.7, part iv). Comparing Laplace transforms turns (2) into

$$\mathbb{E}\,\mathrm{e}^{-\beta T}=\mathrm{e}^{\beta r}\,\mathbb{P}\Bigl(\sup_{c\ge0}\bigl(\mathcal{G}_c-(1+\beta)c\bigr)>(1+\beta)r\Bigr).$$

The probability is that of the ruin of an insurer whose claims follow a gamma process and whose premiums exceed the mean claims by the share $\beta$. [[dufresne1991risk]] give it as a compound geometric sum and tabulate it. Their Table 2 has 0.0743 for $\beta=1$ and $(1+\beta)r=2$, so $\mathbb{E}\,\mathrm{e}^{-T}=0.0743\,\mathrm{e}=0.202$ for $r=1$. This form is also the better one to compute with, because (2) is a small difference of large numbers when $\beta r$ is large. What is new here is that $T$ has this transform.
- **Compared with full-batch descent.** With inputs of exactly equal size there is no noise, and a start slightly above the critical value 2, at $2+\delta$, ends at $2-\delta+O(\delta^2)$: by (1) with $s=1$, $u^2$ follows $\frac12(\delta^2-(\zeta-2)^2)$ to leading order. [[lewkowycz2020large]] show that the curvature falls below the critical value, and [[hofmann2026map]] (Section 5.3, equation 11) has a reflection of this kind for a scalar model whose target is not zero. Here the end lies below the critical value by $r+\frac43$ noise scales on average for large $r$, with a standard deviation close to $\sqrt{4r/3}$. Close to the critical curvature the noise decides: a start at that value, which without noise would stay there, ends an exponentially distributed distance below it.
- **In terms of the network.** The curvature ends at $\zeta_\infty/\eta$. The scale $h$ is four times the variance of the squared inputs, relative to the square of their mean, because the squares are measured in units in which their mean is one. The condition $u_0/h\to0$ says that the width is large compared with $(\eta f(1;\theta_0)/h)^2$.
- **The check.** For the squares 0.95 and 1.05, equally likely, the experiment starts at $r=0$ and at $r=1$, with 8000 runs each. From $r=0$ the largest distance between the measured and the exponential distribution function is 0.010, which is within the sampling error. From $r=1$ the mean of $T$ is 2.33 against 2.31, the mean of $\mathrm{e}^{-T}$ is 0.199 against 0.202, and the mean of $(T-1)^2$ is 4.10 against 4.
- **The convergence is slow for skewed inputs.** In the check above the third moment of the $\xi_i$ is zero, which is the best case. The error bound in the proof is of the order of $\sqrt h$, and for skewed inputs simulations show errors of that size. The experiment also draws $\xi=-3$ with probability 0.1 and $\xi=\frac13$ with probability 0.9, which have the same mean and variance. From $r=1$ the mean of $T$ is then 2.58 at $\varepsilon=0.05$ and 2.43 at $\varepsilon=0.025$, against 2.31.
- **What it does not cover.** Labels that are not zero, batches of more than one example, inputs with more than one dimension and units that are not linear. For inputs that differ by more, there is a limiting law but no formula: [[The curvature that SGD leaves after its loss spikes has a limiting law as a two-layer linear network gets wider]].
- **Earlier work.** The recursion (1), and that a spike occurs with high probability above the critical value and with a polynomially small one below it, are from [[gess2026large]]. They bound the final curvature from above and do not give its law, and a search of the literature on 22 December 2026 found no paper that does.
