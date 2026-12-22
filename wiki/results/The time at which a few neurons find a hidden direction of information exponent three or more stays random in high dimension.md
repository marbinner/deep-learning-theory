---
type: result
summary: "At information exponent three or more the learning times of a few neurons tend in law to independent explosion times of one diffusion. At odd exponents the half of the neurons that start on the wrong side learn only by the noise."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: random-time-at-high-exponent
assumes: ["[[Isotropic Gaussian covariates]]", "[[Labels of plus or minus one whose mean depends on one direction]]", "[[Bounded derivative of the activation with a symmetric law under a Gaussian]]", "[[Uniform initialization on the sphere]]", "[[Correlation loss]]", "[[Spherical online SGD]]", "[[Fixed finite width]]", "[[Dimension tending to infinity]]"]
about: ["[[Computational cost of weak recovery]]", "[[Information exponent]]", "[[Online learning dynamics in teacher-student models]]", "[[Effective dynamics of summary statistics]]"]
models: ["[[Two-layer network]]", "[[Single-index models]]"]
review: draft
---

The setting is that of [[No learning rate schedule lets a wide network find a hidden direction in fewer fresh examples than a sharp count]], but with a [[Fixed finite width|fixed number $m$ of neurons]]. They start [[Uniform initialization on the sphere|uniformly on the sphere]] and are trained by [[Spherical online SGD|one-pass SGD on the sphere]] with the [[Correlation loss]], all on the same [[Isotropic Gaussian covariates|Gaussian inputs]], with [[Labels of plus or minus one whose mean depends on one direction|labels of plus or minus one whose mean depends on $\langle w^\star,x\rangle$]] and [[Bounded derivative of the activation with a symmetric law under a Gaussian|an activation whose derivative is bounded and has a symmetric law]]. The [[Information exponent (definition)|information exponent]] is $\kappa\ge3$. Let $\nu^2=\mathbb{E}\,\varphi'(g)^2$ for $g\sim\mathcal{N}(0,1)$. Let $\psi(s)$ be the mean of the label times the output of a neuron with the overlap $s$ with the hidden direction. Then $\psi'(s)=as^{\kappa-1}(1+O(s))$ with $a=\kappa\alpha_\kappa\beta_\kappa$, the product of the exponent and the two Hermite coefficients of this degree of the mean label and the activation. We take $a>0$. For odd $\kappa$ this only fixes the sign of $w^\star$. For even $\kappa$ it is an assumption on the activation, or else the learning rate has to be negative.

The learning rate is $\eta=c\,d^{-\kappa/2}$ with a constant $c>0$. Let $\xi$ be the solution of

$$\mathrm{d}\xi=\bigl(ac\,\xi^{\kappa-1}-\tfrac12\nu^2c^2\,\xi\bigr)\mathrm{d}\tau+\nu c\,\mathrm{d}B,\qquad\xi(0)\sim\mathcal{N}(0,1),\tag{1}$$

with a Brownian motion $B$, and let $\chi$ be the time at which it goes to infinity.

**1. The learning time is random.** $\chi$ is finite with probability one. The solution goes to $+\infty$ if $\kappa$ is odd, and to $+\infty$ or $-\infty$ if $\kappa$ is even. There is an $s_\circ>0$ such that for $d\to\infty$ the numbers of steps $N_i$ after which $s_i\ge s_\circ$ for the first time ($\lvert s_i\rvert\ge s_\circ$ if $\kappa$ is even) satisfy

$$\frac1{d^{\kappa-1}}\,(N_1,\ldots,N_m)\ \to\ (\chi_1,\ldots,\chi_m)\quad\text{in law}\tag{2}$$

with independent copies $\chi_i$ of $\chi$, although all neurons see the same examples.

**2. Smaller learning rates.** Let $\eta=c_dd^{-\kappa/2}$ with $c_d\to0$. For even $\kappa$, and for odd $\kappa$ on the event $s_i(0)>0$, the noise of the examples does not matter: $\frac{c_d}{d^{\kappa-1}}N_i$ tends in law to $\frac1{a(\kappa-2)\lvert\xi(0)\rvert^{\kappa-2}}$, which is set by the start alone.

**3. Neurons that start on the wrong side.** Let $\kappa$ be odd. Without noise a neuron with $s_i(0)<0$ never finds the direction. With noise it does, and for small $c$ its time has a law of its own: given $\xi(0)<0$ and for $c\to0$

$$c^{2(\kappa-1)/\kappa}\,\chi\ \to\ a^{-2/\kappa}\,\nu^{-2(\kappa-2)/\kappa}\,\chi_-\quad\text{in law},\tag{3}$$

where $\chi_-$ is the time in which $\mathrm{d}Y=Y^{\kappa-1}\mathrm{d}\tau+\mathrm{d}B$ goes from $-\infty$ to $+\infty$.

> [!notation]
> - $\kappa$ — the information exponent.
> - $a$ — the strength of the signal.
> - $\nu$ — the root of the mean square of the derivative of the activation, which is the strength of the noise.
> - $\psi$ — the mean of the label times the output of a neuron, as a function of its overlap.
> - $s_i$ — the overlap of neuron $i$ with the hidden direction, and $s$ that of one neuron. $s_\circ$ is a level.
> - $c$ — the learning rate times $d^{\kappa/2}$, and $c_d$ if it depends on the dimension.
> - $\xi$ — the solution of the limit equation.
> - $\tau$ — the time of the limit equation.
> - $\chi$ — the time at which the solution goes to infinity. $\chi_-$ is the same for an equation without parameters that starts at $-\infty$.
> - $N_i$ — the learning time of neuron $i$.
> - $Y$ — the solution of the limit equation in other units.

## Proof

Let $u_i=\sqrt d\,s_i$ and $\varrho_{ij}=\langle w_i,w_j\rangle$. For one neuron write $x=hw+x_\perp$, $q=\langle w^\star,x\rangle-hs$ and $Z=\eta^2\varphi'(h)^2\lVert x_\perp\rVert^2$. A step is $s^+=\bigl(s+\eta\,y\,\varphi'(h)\,q\bigr)(1+Z)^{-1/2}$. The letter $C$ is a constant that may change.

**One step.** Integration by parts in the Gaussian variables gives $\mathbb{E}[y\,\varphi'(h)\,q]=(1-s^2)\psi'(s)$. Moreover $\mathbb{E}Z=\eta^2\nu^2(d-1)$, $\mathbb{E}Z^2\le C\eta^4d^2$, $0\le1-(1+Z)^{-1/2}\le\min(1,\frac Z2)$ and $\sqrt d\,\eta\,\mathbb{E}\lvert\varphi'(h)q\rvert Z\le C\eta^3d^{3/2}$. With $\eta=c\,d^{-\kappa/2}$ this gives uniformly for $\lvert u\rvert\le M$

$$\begin{aligned}\mathbb{E}[u^+-u]&=d^{1-\kappa}\bigl(ac\,u^{\kappa-1}-\tfrac12\nu^2c^2u+o(1)\bigr),\\\mathbb{E}[(u^+-u)^2]&=d^{1-\kappa}(\nu^2c^2+o(1)),\qquad\mathbb{E}[(u^+-u)^4]\le Cd^{2-2\kappa}.\end{aligned}\tag{4}$$

For the second line note that $y^2=1$ and that $h$ and $q$ are independent with $q\sim\mathcal{N}(0,1-s^2)$. For $\lvert u\rvert\le2s_\circ\sqrt d$ we still have

$$\bigl\lvert\mathbb{E}[u^+-u]-d^{1-\kappa}cd^{(\kappa-1)/2}(1-s^2)\psi'(s)\bigr\rvert\le Cd^{1-\kappa}(\lvert u\rvert+1),\qquad\mathbb{E}[(u^+-u)^2]\le Cd^{1-\kappa}.\tag{5}$$

The new term in the second bound is $u^2\,\mathbb{E}\min(1,\frac Z2)^2\le Cs_\circ^2d\,\eta^4d^2=Cd^{3-2\kappa}$, which is at most $Cd^{1-\kappa}$ because $\kappa\ge2$.

**Several neurons.** The vector of the $u_i$ is not a Markov chain, because the law of a step also depends on the $\varrho_{ij}$. The pair $(u,\varrho)$ is one. Let $G(\varrho)=\mathbb{E}[\varphi'(g)\varphi'(g')]$ for two standard Gaussian variables with the correlation $\varrho$. It is smooth for $\lvert\varrho\rvert<1$, and $G(0)=(\mathbb{E}\varphi'(g))^2=0$. As long as $\lvert u_i\rvert,\lvert u_j\rvert\le M$, one step has

$$\mathbb{E}[(u_i^+-u_i)(u_j^+-u_j)]=d^{1-\kappa}\bigl(c^2G(\varrho_{ij})+o(1)\bigr),\qquad\mathbb{E}[\varrho_{ij}^+-\varrho_{ij}]=d^{1-\kappa}\bigl(c^2G(\varrho_{ij})-c^2\nu^2\varrho_{ij}+o(1)\bigr).$$

In the second formula the part of first order in $\eta$ is $\eta\,\mathbb{E}[y\varphi'(h_i)(h_j-\varrho_{ij}h_i)]$ and the same with $i$ and $j$ exchanged. By the information exponent it is at most $C\eta(\lvert s_i\rvert+\lvert s_j\rvert)^\kappa\le Cd^{-\kappa}$. The variance of a step of $\varrho_{ij}$ is at most $C(\eta^2+\eta^4d^2)$, whose sum over $O(d^{\kappa-1})$ steps tends to zero.

So the drifts and covariances of $(u,\varrho)$ over a step, divided by $d^{1-\kappa}$, tend to those of a diffusion with smooth coefficients, uniformly for $\lvert u_i\rvert\le M$ and $\lvert\varrho_{ij}\rvert\le\frac12$, and by (4) there are no jumps in the limit. The chain starts at $u_i$ that tend to independent $\mathcal{N}(0,1)$ variables, and $\varrho_{ij}\to0$. In the limit $\varrho$ has no noise and starts at the zero of its drift, so it stays there. Then the $u_i$ are independent solutions of (1), and this solution is unique. By the convergence theorem of Stroock and Varadhan for Markov chains the chain, with $d^{\kappa-1}$ steps as the unit of time, converges in law to these independent solutions up to the first exit of one of them from $[-M,M]$. The exit times converge too, because the noise in (1) is not degenerate, so that a solution leaves the interval at once after it has reached the end. After neuron $i$ has left, the others are followed in the same way. For this only the $\varrho_{jk}$ between them are needed.

**The explosion.** We show that for some $p_0>0$ the solution of (1) explodes before the time $3$ with a probability of at least $p_0$ from every start. Then $\chi$ is finite and has an exponential tail. Let $V(u)=-\lvert u\rvert^{-(\kappa-2)}$, which lies between $-\lvert M/2\rvert^{-(\kappa-2)}$ and zero for $\lvert u\rvert\ge M/2$. Applying the generator $L$ of (1) to it gives for $u>0$

$$LV(u)=(\kappa-2)\Bigl(ac-\frac{\nu^2c^2}{2u^{\kappa-2}}-\frac{(\kappa-1)\nu^2c^2}{2u^\kappa}\Bigr)\ge\frac{ac}2\quad\text{for }u\ge\frac M2,\tag{6}$$

if $M$ is large. *Up from $u\ge M$:* let $\rho$ be the time at which the solution from $u$ explodes or falls to $\frac M2$. By (6) $\frac{ac}2\mathbb{E}\rho\le\mathbb{E}V-V(u)\le M^{-(\kappa-2)}$, where $V=0$ after an explosion. So $\rho$ is small, and the probability to fall to $\frac M2$ is at most $2^{-(\kappa-2)}\le\frac12$. *Up from below $-M$ for odd $\kappa$:* the drift is at least $-\frac12\nu^2c^2\xi$, so the solution stays above the Ornstein-Uhlenbeck process with the same noise and start, and it cannot go to $-\infty$ in finite time. Moreover $LV(u)\le-\frac{ac}2$ for $u\le-M$. So the mean of the time to reach $-M$ is at most $\frac2{ac}M^{-(\kappa-2)}$ from every start. *From $[-M,M]$* the solution reaches $M$ before the time $1$ with a probability that is bounded below, because the noise is not degenerate. For odd $\kappa$ these three steps give the claim. For even $\kappa$ the drift is odd, and the first step applies on both sides.

**From $M$ to $s_\circ$.** Choose $s_\circ$ so small that $(1-s^2)\lvert\psi'(s)\rvert\ge\frac a2\lvert s\rvert^{\kappa-1}$ for $\lvert s\rvert\le2s_\circ$. By (5) the drift of $u\ge\frac M2$ is at least $\frac14ac\,d^{1-\kappa}u^{\kappa-1}$ if $M$ is large. Stage $j$ begins when $u\ge U_j=2^jM$ and lasts until $u\ge2U_j$. While $u\ge\frac12U_j$, the drift alone doubles $u$ in at most $CU_j^{-(\kappa-2)}d^{\kappa-1}$ steps. In this many steps the martingale part has a variance of at most $CU_j^{-(\kappa-2)}$ by (5). By Kolmogorov's inequality it is at least $\frac14U_j$ in absolute value at some step with a probability of at most $CU_j^{-\kappa}$. Otherwise $u$ stays above $\frac12U_j$ and the stage ends in time. The sums over $j$ of the lengths, divided by $d^{\kappa-1}$, and of the probabilities are at most $CM^{-(\kappa-2)}$ and $CM^{-\kappa}$, uniformly in $d$. So $N_i/d^{\kappa-1}$ and the time at which $u_i$ passes $M$ differ by an amount that tends to zero in probability if first $d\to\infty$ and then $M\to\infty$. The time at which the solution of (1) passes $M$ tends to $\chi$. For odd $\kappa$ take the interval $[-M_1,M]$ in place of $[-M,M]$ and let $M_1\to\infty$ after $d$. For even $\kappa$ the same argument applies to $-u$. This proves (2).

**Part 2.** Take $d^{\kappa-1}/c_d$ steps as the unit of time. Then the drift of the limit is $au^{\kappa-1}$, and the terms with $c_d$ and the noise vanish. So on every bounded interval $u$ follows $\dot u=au^{\kappa-1}$, which goes to infinity at the time $\frac1{a(\kappa-2)\lvert u(0)\rvert^{\kappa-2}}$ if $u(0)>0$ or $\kappa$ is even. For $c_d\le1$ the errors on the right sides of (5) carry the factor $c_d^2$, because $\mathbb{E}Z$ and $d\eta^2$ are of the order $c_d^2d^{1-\kappa}$ and the other errors are smaller. So the drift of $u\ge\frac M2$ is at least $\frac14ac_d\,d^{1-\kappa}u^{\kappa-1}$. A stage has now at most $CU_j^{-(\kappa-2)}d^{\kappa-1}/c_d$ steps, and the variance of its martingale part is at most $Cc_dU_j^{-(\kappa-2)}$. So the last part of the proof of (2) applies.

**Part 3.** Put $Y=\bigl(\frac a{\nu^2c}\bigr)^{1/\kappa}\xi$, and multiply the time by $a^{2/\kappa}\nu^{2(\kappa-2)/\kappa}c^{2(\kappa-1)/\kappa}$. Then (1) becomes $\mathrm{d}Y=(Y^{\kappa-1}-\delta Y)\mathrm{d}\tau+\mathrm{d}B$ with a number $\delta$ of the order $c^{2/\kappa}$, which tends to zero. Given $\xi(0)<0$ the start $Y(0)$ tends to $-\infty$ in probability. By the second step for the explosion, the mean of the time to reach $-M$ from any start below is at most $CM^{-(\kappa-2)}$, uniformly for small $\delta$. Explosion times from the start $-M$ depend continuously on $\delta$: up to a level $M_1$ this is the continuity of solutions in the coefficients, and from $M_1$ we use the first step with $\sqrt{M_1}$ in place of $\frac M2$ as the lower level. For the equation of $Y$ we have $LV\ge\frac12$ for $Y\ge\sqrt{M_1}$ and $\delta\le1$ if $M_1$ is large. So the solution from $M_1$ falls to $\sqrt{M_1}$ with a probability of at most $M_1^{-(\kappa-2)/2}$, and the mean of the time until it explodes or falls is at most $2M_1^{-(\kappa-2)}$. Both tend to zero for $M_1\to\infty$, uniformly in $\delta\le1$. The explosion time from $-\infty$ is the limit of those from $-M$, which grow with $M$. This proves (3). $\square$

> [!notation]
> - $u_i$ — the overlap in units of $d^{-1/2}$. $u$ is the vector of them, or that of one neuron.
> - $\varrho_{ij}$ — the overlap of two neurons, and $\varrho$ all of them, or one value.
> - $h$ — the input $\langle w,x\rangle$ of a neuron.
> - $x_\perp$ — the part of the input that is orthogonal to the weight vector.
> - $q$ — the component of this part along the hidden direction.
> - $Z$ — the square of the length of a step.
> - $C$ — a constant.
> - $M$, $M_1$ — large numbers.
> - $g$ — a standard Gaussian variable.
> - $G$ — the correlation of the derivatives of the activation at two correlated Gaussian inputs.
> - $p_0$ — a lower bound on a probability.
> - $V$ — a function whose mean grows along the solution.
> - $\rho$ — an exit time.
> - $U_j$ — the level at which stage $j$ begins.
> - $\delta$ — a number that tends to zero.

## Remarks

- **An example.** $\kappa=3$, the mean label $\operatorname{sgn}(v)\operatorname{sgn}(\lvert v\rvert-\sqrt{2\log2})$ at the coordinate $v$ along the hidden direction, and $\varphi'(v)=\operatorname{sgn}(\lvert v\rvert-v_0)$ with the median $v_0\approx0.674$ of the absolute value of a standard Gaussian variable. Then $\nu=1$ and $a\approx0.474$. Let $c=1$. A quarter of the runs learn before $3.63\,d^2$ steps, half before $7.00\,d^2$ and three quarters before $12.7\,d^2$. In simulations with $s_\circ=\frac12$ the shares at these times are $0.36$, $0.58$ and $0.80$ in dimension $25$, and $0.30$, $0.54$ and $0.77$ in dimension $100$. They go to the predicted shares like $d^{-1/2}$, because a run reaches a fixed overlap a little before the diffusion explodes.
- **Two sources of randomness.** At this learning rate the start and the noise of single examples both contribute at leading order. At smaller rates only the start is left for neurons on the right side. For odd $\kappa$ a neuron on the wrong side is moved over by the noise for every fixed $c>0$, after a time that grows like $c^{-2(\kappa-1)/\kappa}$ for $c\to0$. The limit (3) is approached slowly.
- **Information exponent two is different.** There the learning time is a deterministic multiple of $d\log d$ plus a random delay of the order $d$ ([[Online SGD from a random start learns along a fixed curve after a random delay if the leading growth rate is simple]]). So the relative spread vanishes, slowly. Here it does not.
- **Many neurons.** That the times are independent is what makes width useful: the first of $m$ neurons is the fastest of $m$ independent draws. How much this saves for large $m$ is the subject of [[No learning rate schedule lets a wide network find a hidden direction in fewer fresh examples than a sharp count]].
- **The mean for $\kappa=3$.** $\mathbb{E}\chi_-=\frac{\sqrt{2\pi}}3\,6^{1/6}\,\Gamma_0(\tfrac16)\approx6.27$ with the gamma function $\Gamma_0$. The mean time from $-\infty$ to $+\infty$ is $2\int_{-\infty}^\infty\int_{-\infty}^v\mathrm{e}^{-\frac23(v^3-v_1^3)}\,\mathrm{d}v_1\,\mathrm{d}v$. In the variable $v_2=v-v_1$ the integral over $v$ is Gaussian, which leaves $\sqrt{2\pi}\int_0^\infty v_2^{-1/2}\mathrm{e}^{-v_2^3/6}\,\mathrm{d}v_2$.
- **What was known.** Diffusions for overlaps in units of $d^{-1/2}$ near a point without information are due to [[benarous2022highdimensional]], who give one for tensor PCA with a strong signal (Section 3.4). We did not find the law of the learning time, the independence of neurons on one stream or (3) in earlier work.
- **What is used of the label.** If $y$ is not $\pm1$, but its law given $x$ depends only on $\langle w^\star,x\rangle$ and it has a finite fourth moment also after multiplication by $\langle w^\star,x\rangle$, the same proof gives (1) with the noise $\mathbb{E}[y^2\langle w^\star,x\rangle^2]\,\nu^2c^2$ and the damping $\frac12\mathbb{E}[y^2]\,\nu^2c^2$. That the mean of $\varphi'(g)$ is zero is needed for $m\ge2$. Otherwise the examples move all neurons together.

> [!notation]
> - $\operatorname{sgn}$ — the sign of a number.
> - $v$ — a real variable, and $v_1$, $v_2$ two others. $v_0$ is the median of the absolute value of a standard Gaussian variable.
> - $\Gamma_0$ — the gamma function.
> - $\alpha_\kappa$ — the Hermite coefficient of degree $\kappa$ of the mean label.
> - $\beta_\kappa$ — that of the activation.
