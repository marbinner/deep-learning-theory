---
type: result
summary: "A process whose steps and start fluctuations vanish with the dimension leaves an unstable point along a curve that a random amplitude with an explicit law selects: one of two curves with a random delay, if the growth rate is simple."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
assumes: ["[[Learning rate of order one over the input dimension]]", "[[Dimension tending to infinity]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Closure of training on a small state]]", "[[Critical points and saddle points]]"]
review: draft
---

This is a statement about random processes. It is written for the numbers that a theory of training follows, such as the overlaps of online SGD. The data, the target and the network enter an application through the conditions (a) to (d).

**The process.** Let $\mathcal{Z}\subset\mathbb{R}^q$ be a closed convex set with interior points. For every dimension $d$ let $z_0,z_1,\dots$ be random points of $\mathcal{Z}$ with

$$z_{k+1}=z_k+\eta\,\bigl(F(z_k)+\varrho_k+\Psi_{k+1}\bigr),\qquad \eta=\frac{c_\eta}d ,\qquad \mathbb{E}[\Psi_{k+1}\mid\mathcal{A}_k]=0 ,$$

where $c_\eta>0$ is fixed and $\mathcal{A}_k$ is what is known after $k$ steps. It holds $z_k$ and $\varrho_k$. We write $\bar z_t$ for the solution of the closed equation $\frac{\mathrm{d}z}{\mathrm{d}t}=F(z)$ from a point $\bar z_0$, and compare it with the process at the time $t=\eta k$.

**The conditions.**

- *(a) Small remainder and bounded moments.* For every compact part of $\mathcal{Z}$ there is a $C$ with $\lVert\varrho_k\rVert\le C/d$ and $\mathbb{E}[\lVert\Psi_{k+1}\rVert^4\mid\mathcal{A}_k]\le C$ whenever $z_k$ is in this part. There the covariance matrix of $\Psi_{k+1}$ given $\mathcal{A}_k$ tends to $\Gamma(z_k)$ uniformly as $d\to\infty$, with a continuous function $\Gamma$.
- *(b) Random start.* $z_0=\bar z_0+\zeta_d/\sqrt d$, where $\mathbb{E}\lVert\zeta_d\rVert^2$ is bounded and $\zeta_d$ converges in law to a random vector $\zeta$.
- *(c) Closed equation.* $F$ is Lipschitz on every compact part of $\mathcal{Z}$, and solutions that start in $\mathcal{Z}$ stay in it. The solution $\bar z_t$ stays in the interior of $\mathcal{Z}$ and converges exponentially fast to a point $z_\circ$ of the interior. Near the points $\bar z_t$ and $z_\circ$, $F$ has two continuous derivatives.
- *(d) Instability.* The matrix $DF(z_\circ)$ of the derivatives of $F$ has a real eigenvalue $\mu>0$ with as many independent eigenvectors as its multiplicity. All other eigenvalues have a real part smaller than $\mu$. Let $\mathcal{U}$ be the space of the eigenvectors of $\mu$.

**The curves that leave the point.** For $v\in\mathcal{U}$ let $\psi(v)$ be the limit, as $\tau\to\infty$, of the value at time $\tau$ of the solution that starts at $z_\circ+\mathrm{e}^{-\mu\tau}v$. Then $t\mapsto\psi(\mathrm{e}^{\mu t}v)$ is the solution that comes out of $z_\circ$ in the direction $v$, with $\psi(\mathrm{e}^{\mu t}v)-z_\circ$ close to $\mathrm{e}^{\mu t}v$ long before time zero. We assume that this solution exists for all $t$ for almost every value $v$ of the vectors $\Xi$ and $\Pi_0\zeta$ defined next.

**The amplitude.** Let $\Phi_{t,\tau}$ be the matrix that solves $\frac{\mathrm{d}}{\mathrm{d}t}\Phi_{t,\tau}=DF(\bar z_t)\,\Phi_{t,\tau}$ with $\Phi_{\tau,\tau}=I$. The limits $\Pi_\tau=\lim_{t\to\infty}\mathrm{e}^{-\mu t}\Phi_{t,\tau}$ exist. Let

$$\Xi=\Pi_0\zeta+\Xi',\qquad \Xi'\sim\mathcal{N}\Bigl(0,\ c_\eta\int_0^\infty\Pi_t\,\Gamma(\bar z_t)\,\Pi_t^\top\,\mathrm{d}t\Bigr)\ \text{ independent of }\zeta,\qquad T_d=\frac{\log d}{2\mu}.$$

**1. The path of a run.** There are random vectors $\Xi_d\in\mathcal{U}$, computed from the run, that converge in law to $\Xi$, such that for every $\tau_1$

$$\sup_{t\le T_d+\tau_1}\bigl\lVert z_{\lfloor t/\eta\rfloor}-\bigl[\bar z_t+\psi(\mathrm{e}^{\mu(t-T_d)}\,\Xi_d)-z_\circ\bigr]\bigr\rVert\to0\quad\text{in probability.}\tag{1}$$

Where $\psi$ is not defined for the value of $\Xi_d$, which happens with a probability that tends to zero, we read the left side as infinite.

If $\mu$ is a simple eigenvalue with the eigenvector $e$, there are two curves, $\Upsilon^\pm_t=\psi(\pm\mathrm{e}^{\mu t}e)$. With $\Xi_d=\xi_de$ the run follows the curve that belongs to the sign of $\xi_d$, and at the time $t$ it is at the place $t-T_d+\frac1\mu\log\lvert\xi_d\rvert$ of the curve. So the runs differ in one number, a delay, and in the side. (A run with $\xi_d=0$ stays near $z_\circ$. This has a vanishing probability if $\Xi$ has no atom at zero, for example whenever $\Xi'$ is not zero.) If $\mu$ is a multiple eigenvalue, the direction of $\Xi_d$ is random too. It selects one of a family of curves, and the length of $\Xi_d$ sets the delay.

**2. How long the closed equation holds.** Let $\hat z_t$ be the solution of the closed equation from the actual start $z_0$. For every $\delta<\frac1{2\mu}$ the largest distance between $z_{\lfloor t/\eta\rfloor}$ and $\hat z_t$ up to the time $\delta\log d$ tends to zero in probability. At the time $T_d+\tau$ the pair of the two converges in law to $\psi(\mathrm{e}^{\mu\tau}\Xi)$ and $\psi(\mathrm{e}^{\mu\tau}\Pi_0\zeta)$. These are different unless $\Xi'=0$.

**3. Long times.** Suppose that in (a) the moments of every order are bounded, and that for almost every value $v$ of $\Xi$ the solution $\psi(\mathrm{e}^{\mu t}v)$ converges as $t\to\infty$ to a point at which $F$ is zero, near which $F$ has a continuous derivative on $\mathcal{Z}$, and at which all eigenvalues of $DF$ have a negative real part. Then (1) holds with $t\le d^a$ in place of $t\le T_d+\tau_1$, for every $a>0$. For every $a$ and $\varepsilon>0$ there is a $C$ such that for all large $d$, with a probability of at least $1-\varepsilon$, the distance to the end point is at most $d^{-1/2+\varepsilon}$ at all times between $C\log d$ and $d^a$.

> [!notation]
> - $\mathcal{Z}$ — the set in which the process moves.
> - $z_k$ — the state after $k$ steps. $\bar z_t$ is the solution of the closed equation from $\bar z_0$, and $\hat z_t$ the one from $z_0$.
> - $z_\circ$ — the unstable point to which $\bar z_t$ converges.
> - $q$ — the number of coordinates of the state.
> - $F$ — the velocity of the state in the closed equation.
> - $D$ — the derivative: $DF$ is the matrix of the derivatives of $F$.
> - $\varrho_k$ — the part of the mean step that the closed equation leaves out. $\varrho'_k$, in the proof, is what the linear equation for the deviation leaves out.
> - $\Psi_k$ — the noise of step $k$.
> - $\mathcal{A}_k$ — what is known after $k$ steps.
> - $\Gamma$ — the covariance matrix of the noise of one step, as a function of the state.
> - $\zeta_d$ — the deviation of the start from $\bar z_0$ times $\sqrt d$, and $\zeta$ its limit in law.
> - $\mu$ — the largest growth rate at the unstable point.
> - $\mathcal{U}$ — the space of the directions with this growth rate.
> - $\psi$ — the map from a direction and size $v$ to a point on the curve that leaves in this direction.
> - $\Upsilon^\pm_t$ — the two curves if the space $\mathcal{U}$ has one dimension.
> - $\Phi_{t,\tau}$ — the matrix that carries a small deviation from time $\tau$ to time $t$ along $\bar z$.
> - $\Pi_\tau$ — the part of it that is left for large $t$, divided by $\mathrm{e}^{\mu t}$. $\Pi$ without an index is the projection onto $\mathcal{U}$.
> - $\Xi$ — the amplitude: the random size and direction with which the process leaves. $\Xi'$ is the part that the noise of the steps adds, and $\Xi_d$ the amplitude of one run.
> - $\xi_d$ — the amplitude of a run as a number, if $\mathcal{U}$ has one dimension.
> - $e$ — an eigenvector for $\mu$.
> - $T_d$ — the time at which a deviation of the order $d^{-1/2}$ has grown to order one.
> - $\tau$, $\tau_1$ — times.
> - $v$ — an element of $\mathcal{U}$.
> - $a$, $\delta$, $\varepsilon$ — positive numbers.
> - $C$ — a constant that does not depend on the dimension and may change from line to line.

## Proof

Let $t_k=\eta k$ and $\Delta_k=z_k-\bar z_{t_k}$. Constants $C$ do not depend on $d$ and not on the numbers $\Lambda$ and $\kappa$ below.

**Step 1: small deviations.** Let $A=DF(z_\circ)$ and $A_t=DF(\bar z_t)$. By (d), $\lVert\mathrm{e}^{At}\rVert\le C\mathrm{e}^{\mu t}$ for $t\ge0$, and $\mathrm{e}^{-\mu t}\mathrm{e}^{At}$ converges to the projection $\Pi$ onto $\mathcal{U}$ along the other generalized eigenspaces. By (c), $\int_0^\infty\lVert A_t-A\rVert\,\mathrm{d}t<\infty$. From

$$\Phi_{t,\tau}=\mathrm{e}^{A(t-\tau)}+\int_\tau^t\mathrm{e}^{A(t-u)}(A_u-A)\Phi_{u,\tau}\,\mathrm{d}u$$

and Grönwall's inequality, $\lVert\Phi_{t,\tau}\rVert\le C\mathrm{e}^{\mu(t-\tau)}$ for $t\ge\tau$. With this bound the integral, multiplied by $\mathrm{e}^{-\mu t}$, converges as $t\to\infty$ by dominated convergence. So $\Pi_\tau$ exists, has values in $\mathcal{U}$, and $\lVert\Pi_\tau\rVert\le C\mathrm{e}^{-\mu\tau}$.

**Step 2: the curves.** Let $\omega$ and $\omega'$ be two solutions of the closed equation whose distances from $z_\circ$ at the times $t\le\kappa-\kappa_1$ are at most $C\mathrm{e}^{\mu(t-\kappa)}$. Their difference solves $\frac{\mathrm{d}}{\mathrm{d}t}(\omega-\omega')=A(\omega-\omega')+O\bigl((\lVert\omega-z_\circ\rVert+\lVert\omega'-z_\circ\rVert)\lVert\omega-\omega'\rVert\bigr)$, and the integral of the factor in the last term is bounded. So $\lVert\omega_t-\omega'_t\rVert\le C\mathrm{e}^{\mu t}\lVert\omega_0-\omega'_0\rVert$. With $\omega'=z_\circ$ the same argument shows that a solution from a point at a distance of at most $C\mathrm{e}^{-\mu\kappa}$ does stay within $C'\mathrm{e}^{\mu(t-\kappa)}$ up to the time $\kappa-\kappa_1$, if $\kappa_1$ is a large enough constant. With the function $z_\circ+\mathrm{e}^{\mu(t-\kappa)}v$, $v\in\mathcal{U}$, which solves the equation up to $O(\mathrm{e}^{2\mu(t-\kappa)}\lVert v\rVert^2)$, in place of $\omega'$ it shows that the solution from $z_\circ+\mathrm{e}^{-\mu\kappa}v$ is within $C\mathrm{e}^{2\mu(t-\kappa)}\lVert v\rVert^2$ of this function. Hence the solution from $z_\circ+\mathrm{e}^{-\mu\kappa'}v$ is, after the time $\kappa'-\kappa$, within $C\mathrm{e}^{-2\mu\kappa}$ of $z_\circ+\mathrm{e}^{-\mu\kappa}v$, and the two stay within $C\mathrm{e}^{\mu(\kappa-\kappa_1)}\mathrm{e}^{-2\mu\kappa}\le C\mathrm{e}^{-\mu\kappa}$ of each other for a further time $\kappa-\kappa_1$. So the limit that defines $\psi$ exists up to the time $-\kappa_1$, uniformly for bounded $v$, and beyond it as long as the solution exists. Over a bounded further time, solutions depend on their start in a Lipschitz way. Together:

*Let $\mathcal{M}$ be a compact set of $v$ for which $\psi(\mathrm{e}^{\mu t}v)$ exists up to the time $\tau_1$. There are $C$ and $\kappa_0$ such that the following holds for $\kappa\ge \kappa_0$, $v\in\mathcal{M}$ and $\omega_0\in\mathcal{Z}$ with $\nu'=\lVert\omega_0-z_\circ-\mathrm{e}^{-\mu\kappa}v\rVert\le\mathrm{e}^{-\mu\kappa}/C$. The solution from $\omega_0$ exists up to the time $\kappa+\tau_1$, and*

$$\lVert\omega_t-\psi(\mathrm{e}^{\mu(t-\kappa)}v)\rVert\le C\mathrm{e}^{\mu\kappa}\bigl(\nu'+\mathrm{e}^{-2\mu\kappa}\bigr)\quad\text{for }t\le\kappa+\tau_1.\tag{2}$$

The set of $v$ for which the solution exists up to a given time is open.

**Step 3: the deviation grows like $d^{-1/2}\mathrm{e}^{\mu t}$ and not faster.** Let $\kappa\ge1$, $\Lambda\ge1$ with $\Lambda\mathrm{e}^{-\mu\kappa}\le c_0$ for a small constant $c_0$, let $s_1=T_d-\kappa$, let $k_2$ be the last step with $t_k\le s_1$, and for $k\le k_2$

$$\rho_k=\Lambda\,d^{-1/2}\,\mathrm{e}^{\mu t_k}\,(1+s_1-t_k)^2 .$$

As $d^{-1/2}\mathrm{e}^{\mu s_1}=\mathrm{e}^{-\mu\kappa}$, we have $\rho_k\le C\Lambda\mathrm{e}^{-\mu\kappa}$. If $c_0$ is small, then all points within $\rho_k$ of $\bar z_{t_k}$ are in the region where $F$ has two bounded derivatives. Let $k_1$ be the first step $k\le k_2$ with $\lVert\Delta_k\rVert>\rho_k$, and $k_1=\infty$ if there is none. For $k<k_1$ Taylor's formula for $F$, for $\bar z$ and for $\Phi$ gives

$$\Delta_{k+1}=\Phi_{t_{k+1},t_k}\Delta_k+\eta\,(\Psi_{k+1}+\varrho'_k),\qquad\lVert\varrho'_k\rVert\le C\bigl(\lVert\Delta_k\rVert^2+\tfrac1d\bigr).$$

So up to the step $k_1$, $\Delta_k$ is equal to

$$\hat\Delta_k=\Phi_{t_k,0}\Delta_0+\eta\sum_{i<\min(k,k_1)}\Phi_{t_k,t_{i+1}}\bigl(\Psi_{i+1}+\varrho'_i\bigr),$$

which we use for all $k\le k_2$. The events $\{i<k_1\}$ belong to $\mathcal{A}_i$, so the terms with $\Psi$ are uncorrelated. The root of the mean square of their sum is at most $C(\eta^2\sum_i\mathrm{e}^{2\mu(t_k-t_i)})^{1/2}\le Cd^{-1/2}\mathrm{e}^{\mu t_k}$. For $i<k_1$ also $\lVert\Delta_i\rVert^2\le\rho_i\lVert\hat\Delta_i\rVert$. For $\varpi_k=\mathrm{e}^{-\mu t_k}(\mathbb{E}\lVert\hat\Delta_k\rVert^2)^{1/2}$ this gives $\varpi_k\le Cd^{-1/2}+C\eta\sum_{i<k}\rho_i\varpi_i$, and

$$\eta\sum_{i\le k_2}\rho_i\le C\Lambda d^{-1/2}\int_0^{s_1}\mathrm{e}^{\mu t}(1+s_1-t)^2\,\mathrm{d}t+C\le C\Lambda\mathrm{e}^{-\mu\kappa}+C\le C .$$

By Grönwall's inequality

$$\mathbb{E}\lVert\hat\Delta_k\rVert^2\le\frac Cd\,\mathrm{e}^{2\mu t_k}\qquad(k\le k_2).\tag{3}$$

In a time interval from $n$ to $n+1$ write $\Phi_{t_k,t_{i+1}}=\Phi_{t_k,n}\Phi_{t_{i+1},n}^{-1}$, with bounded factors. Doob's inequality for the martingale $\eta\sum_i\Phi_{t_{i+1},n}^{-1}\Psi_{i+1}$ and (3) show that the mean of the largest $\lVert\hat\Delta_k\rVert^2$ in the interval is at most $\frac Cd\mathrm{e}^{2\mu n}$. By Markov's inequality the probability that $\lVert\hat\Delta_k\rVert$ exceeds $\rho_k$ somewhere in the interval is at most $C\Lambda^{-2}(1+\max(s_1-n-1,0))^{-4}$. The sum over $n$ is

$$\mathbb{P}(k_1\le k_2)\le C\Lambda^{-2},\qquad\text{and for fixed }\tau_1\colon\ \mathbb{P}(t_{k_1}\le\tau_1)\to0 .\tag{4}$$

**Step 4: the amplitude.** Let $\hat\Delta'_k$ be $\hat\Delta_k$ without the terms $\varrho'$. By (3),

$$\mathbb{E}\lVert\hat\Delta_{k_2}-\hat\Delta'_{k_2}\rVert\le C\eta\sum_i\mathrm{e}^{\mu(s_1-t_i)}\,\frac{\mathrm{e}^{2\mu t_i}+1}d\le C\bigl(\mathrm{e}^{-2\mu\kappa}+d^{-1/2}\mathrm{e}^{-\mu\kappa}\bigr).\tag{5}$$

Let

$$\Xi_d=\Pi_0\zeta_d+\sqrt d\,\eta\sum_{i<\min(k_2,k_1)}\Pi_{t_{i+1}}\Psi_{i+1} .$$

As $\mathrm{e}^{\mu\kappa}=\sqrt d\,\mathrm{e}^{-\mu s_1}$, the difference $\mathrm{e}^{\mu\kappa}\hat\Delta'_{k_2}-\Xi_d$ is the same expression with $\mathrm{e}^{-\mu s_1}\Phi_{t_{k_2},\tau}-\Pi_\tau$ in place of $\Pi_\tau$. This tends to zero for every $\tau$ and is at most $C\mathrm{e}^{-\mu\tau}$. So for fixed $\kappa$ the difference tends to zero in mean square as $d\to\infty$.

*The law of $\Xi_d$.* The terms with $t_i>\tau_1$ have a mean square of at most $C\mathrm{e}^{-2\mu\tau_1}$ together. The others form a martingale. On $[0,\tau_1]$ the process converges to $\bar z$ uniformly in probability, and (4) holds. So by (a) the sum of the conditional covariance matrices tends to $c_\eta\int_0^{\tau_1}\Pi_t\Gamma(\bar z_t)\Pi_t^\top\,\mathrm{d}t$ in probability, since $d\,\eta^2=c_\eta\eta$. The sum of the conditional fourth moments is at most $Cd^2\eta^4/\eta\to0$. By the central limit theorem for martingales, given $\mathcal{A}_0$, the law of the sum tends to the Gaussian law with this covariance matrix, whatever $\zeta_d$ is. Let first $d\to\infty$ and then $\tau_1\to\infty$: $\Xi_d$ converges in law to $\Xi$.

**Step 5: part 1.** Fix $\tau_1$ and $\varepsilon>0$. Choose a compact set $\mathcal{M}$ as in step 2 that contains $\Xi_d$ with a probability above $1-\varepsilon$ for all large $d$. It can be chosen for all large $\kappa$ together, because the limit law of $\Xi_d$ does not depend on $\kappa$. Fix $\kappa\ge\kappa_0$ so large that $\Lambda=c_0\mathrm{e}^{\mu\kappa/2}\ge1$. By (4), up to a probability of $C\mathrm{e}^{-\mu\kappa}$, $z_{k_2}=\bar z_{t_{k_2}}+\hat\Delta_{k_2}$. By (5), step 4 and since $\bar z_{t_{k_2}}\to z_\circ$ as $d\to\infty$, the probability of

$$\lVert z_{k_2}-z_\circ-\mathrm{e}^{-\mu\kappa}\Xi_d\rVert>\mathrm{e}^{-\frac32\mu\kappa}$$

is at most $C\mathrm{e}^{-\mu\kappa/2}$ for all large $d$. If $\Xi_d\in\mathcal{M}$ and the event above does not occur, then by (2) the solution of the closed equation from $z_{k_2}$ is within $C\mathrm{e}^{-\mu\kappa/2}$ of $\psi(\mathrm{e}^{\mu(t-\kappa)}\Xi_d)$ at every time $t\le\kappa+\tau_1$ after the step $k_2$. Over the fixed time $\kappa+\tau_1$ the process stays near this solution: with $F$ Lipschitz near the compact set of these solutions, Doob's inequality for $\eta\sum\Psi_i$ and Grönwall's inequality the largest distance tends to zero in probability as $d\to\infty$. This is (1) for the times from $t_{k_2}$ on, because $\bar z_t-z_\circ$ tends to zero there. Before that, up to a probability of $C\mathrm{e}^{-\mu\kappa}$, $\lVert z_k-\bar z_{t_k}\rVert\le\rho_k\le C\Lambda\mathrm{e}^{-\mu\kappa}\le C\mathrm{e}^{-\mu\kappa/2}$, and by (2) $\lVert\psi(\mathrm{e}^{\mu(t-T_d)}\Xi_d)-z_\circ\rVert\le C\mathrm{e}^{-\mu\kappa}$ for $\Xi_d\in\mathcal{M}$. So the largest distance in (1) is at most $C\mathrm{e}^{-\mu\kappa/2}$, up to a probability of $\varepsilon+C\mathrm{e}^{-\mu\kappa/2}+o(1)$. The vector $\Xi_d$ depends on $\kappa$, through $k_2$ and $k_1$. It remains to choose one for each run that serves for every $\tau_1$. We have shown two things for each $\kappa$. As $d\to\infty$, $\Xi_d$ converges in law to $\Xi$. And for every $\tau_1$ and $\nu>0$ the probability that the largest distance in (1) exceeds $\nu$ has an upper limit in $d$ that tends to zero as $\kappa\to\infty$. So for $n=1,2,\dots$ there are $\kappa_n$ and $d_n$, both increasing to infinity, such that for $\kappa=\kappa_n$ and all $d\ge d_n$ the distance in (1) with $\tau_1=n$ exceeds $\frac1n$ with a probability of at most $\frac1n$, and the law of $\Xi_d$ is within $\frac1n$ of that of $\Xi$ in a metric for convergence in law. Take $\kappa=\kappa_n$ for $d_n\le d<d_{n+1}$. As the supremum in (1) grows with $\tau_1$, this gives (1) for every $\tau_1$.

**Part 2.** For $\delta<\frac1{2\mu}$ and any fixed $\kappa$ we have $\delta\log d\le s_1$ for large $d$, and $\rho_k$ tends to zero uniformly for $t_k\le\delta\log d$. So $z_k-\bar z_{t_k}$ tends to zero by (4). At the times $t_k$ the solution $\hat z_t$ is a process of the form above with $\Psi=0$ and a remainder of at most $C/d$ on compact parts, since one step of length $\eta$ along $F$ misses the solution by $O(\eta^2)$. So steps 3 to 5 hold for it with $\Pi_0\zeta_d$ in place of $\Xi_d$. In particular it exists up to the time $T_d+\tau$ with a probability that tends to one. This gives the first claim, and with the joint limit of $\Pi_0\zeta_d$ and $\Xi_d$ from step 4 the second. For every $\tau$ the point $\psi(\mathrm{e}^{\mu\tau}v)$ determines $v$, since solutions are unique backwards in time and $\psi(\mathrm{e}^{\mu\tau}v)=z_\circ+\mathrm{e}^{\mu\tau}v+O(\mathrm{e}^{2\mu\tau}\lVert v\rVert^2)$ as $\tau\to-\infty$.

**Part 3.** We may take $\varepsilon<1$. Let $z_\infty$ be an end point as in the statement. There is a norm $\lvert\cdot\rvert$, given by a positive definite quadratic form, and numbers $\alpha',r_0>0$ such that solutions in $\mathcal{Z}$ that start with $\lvert\omega_0-z_\infty\rvert\le r_0$ satisfy $\lvert\omega_t-z_\infty\rvert\le\mathrm{e}^{-\alpha't}\lvert\omega_0-z_\infty\rvert$. Divide time into intervals of length one. For the interval $n$ let $\nu_n$ be the largest distance between the process and the solution that starts at the state of the process at the beginning of the interval, stopped when the process is farther than $2r_0$ from $z_\infty$. By the inequality of Burkholder, Davis and Gundy and Grönwall's inequality $\mathbb{E}\,\nu_n^p\le C_pd^{-p/2}$ for every $p$ and every interval that starts within $r_0$. So the probability that some $\nu_n$ with $n\le d^a$ exceeds $\nu=d^{-1/2+\varepsilon/2}$ is at most $C_pd^{a-p\varepsilon/2}$, which tends to zero if $p>2a/\varepsilon$. If none does, then from one interval to the next the distance $\lvert z-z_\infty\rvert$ is multiplied by at most $\mathrm{e}^{-\alpha'}$ and grows by at most $C\nu$. So a process that starts an interval within $r_0$ stays within $r_0+C\nu$, and after $n$ intervals it is within $\mathrm{e}^{-\alpha'n}r_0+C\nu$, up to the time $d^a$.

It remains to get there. The set of $v$ for which $\psi(\mathrm{e}^{\mu t}v)$ ends at a point of this kind is open, and the end point is constant near each $v$. So a compact set $\mathcal{M}$ of such $v$ has finitely many end points, and one time $\tau_1$ at which $\psi(\mathrm{e}^{\mu\tau_1}v)$ is within a given small distance of its end point for all $v\in\mathcal{M}$. By part 1 the process is near this point at the time $T_d+\tau_1$, and the argument above applies from there. The vector $\Xi_d$ is that of part 1, for every $a$. $\square$

> [!notation]
> - $\Delta_k$ — the deviation of the process from $\bar z$ after $k$ steps. $\hat\Delta_k$ and $\hat\Delta'_k$ are the same without noise after the step $k_1$, and without $\varrho'$ too.
> - $A$ — the derivative of $F$ at $z_\circ$. $A_t$ is the one at $\bar z_t$.
> - $u$ — a time between $\tau$ and $t$.
> - $\omega_t$ — a solution of the closed equation. $\omega'_t$ is another one.
> - $\mathcal{M}$ — a compact set of amplitudes.
> - $\kappa$ — how long before $T_d$ the linear description is left. $\kappa'$, $\kappa_0$ and $\kappa_1$ are constants of the same kind.
> - $\Lambda$ — a large number.
> - $c_0$, $r_0$ — small constants.
> - $\alpha'$ — the rate at which solutions come to a stable point.
> - $s_1$ — the time $T_d-\kappa$.
> - $\rho_k$ — the bound on the deviation after $k$ steps.
> - $k_1$, $k_2$ — the first step at which the bound fails, and the last step before the time $s_1$.
> - $\varpi_k$ — the size of the deviation divided by $\mathrm{e}^{\mu t_k}$.
> - $z_\infty$ — the point at which a curve ends.
> - $\nu$ — a small distance, with an index or a prime where there are several.

## Remarks

- **Where it applies.** To the overlaps of networks with a fixed number of weight vectors on Gaussian inputs ([[Online SGD from a random start learns along a fixed curve after a random delay if the leading growth rate is simple]]), and to online SGD on fresh copies of a planted matrix, where everything can be computed ([[Online SGD finds a planted matrix along a logistic curve after a random delay with an explicit law]]).
- **What is known.** That small noise makes a process leave a saddle after a time $\frac1\mu\log\frac1{\text{noise}}$ with a random delay $-\frac1\mu\log\lvert\text{Gaussian}\rvert$ is classical. [[turner2007convergence]] proves it for jump processes and diffusions in the plane that start on the curve into the saddle, and also shows convergence to the curve that leaves it (Theorems 5.3 and 6.2). [[bakhtin2008exit]] has the exit time and the side in any dimension for a simple leading eigenvalue (Theorem 1), and [[almadamonter2011normal]] allows a random start on the same scale in the plane (Theorem 1). [[bakhtin2011noisy]] follows a diffusion in any fixed dimension through a chain of saddle points, with random deviations at each entrance (Theorem 5.1). [[baker2018persistence]] proves on the line, for a start at a distance $\varepsilon$ from the point and noise whose variance is $\varepsilon$ times a function that vanishes there, that the path after the time $\frac1\mu\log\frac1\varepsilon$ is that of the equation without noise from a random point, which is the map $\psi$ of a random amplitude (Theorem 2.2). For population processes that leave an absorbing boundary, [[barbour2015escape]] describes the whole path as the solution "with a random time delay" (Theorem 1.1), where the amplitude comes from a branching process. For the last part, [[barbour2026convergence]] bounds the time for which a jump process stays near a stable point (Proposition 3.6).
- **What this version adds** is the combination that online learning needs: steps in discrete time whose noise has four moments, a leading eigenvalue that may be multiple, no condition that the equation can be made linear by a smooth map, and one statement for the whole path. If the noise has moments of every order, the statement reaches up to any power of the dimension. The random start, several coordinates and the map $\psi$ are known for diffusions from the papers above. The proof uses standard steps.
- **The order of the error.** The proof gives no rate. Two effects make the error of (1) larger than $d^{-1/2}$ in general. The first is slow relaxation. If the state relaxes to $z_\circ$ at a rate $\alpha_1<\mu$ in some direction, then at the time $T_d$ this deviation is still of the order $d^{-\alpha_1/(2\mu)}$. The term $\bar z_t-z_\circ$ in (1) accounts for it as long as the run is near $z_\circ$. Around the time $T_d$ the curve carries this deviation along, and it no longer decays like $\bar z_t-z_\circ$. So it adds an error of this same order. The second is a further growing direction. If $DF(z_\circ)$ has another eigenvalue with a real part $\mu_2$ between $0$ and $\mu$, the deviation in its direction has grown to the order $d^{-(\mu-\mu_2)/(2\mu)}$ at the time $T_d$, and (1) has no term for it.
- **Smaller learning rates.** If $\eta d\to0$, the noise has no part in the limit, and $\Xi=\Pi_0\zeta$. The proof is the same if $\lVert\varrho_k\rVert$ is smaller than $d^{-1/2}$ by a factor that tends to zero. For online SGD the part of the velocity that is proportional to $\eta d$ therefore has to stay in $F$, unless $\eta$ is much smaller than $d^{-3/2}$. Then $F$ depends on $d$, which the theorem as stated does not allow. The proof carries over if $\mu$ is a simple eigenvalue in the limit, and if (c) and (d) hold for each of these functions with constants that do not depend on $d$. The solution from the start, $\mu$ and $\psi$ are then those for the given $\eta d$. The change of $\mu$ moves the time $\frac{\log d}{2\mu}$ by the order of $\eta d\log d$. A multiple eigenvalue may split, and this matters unless $\eta d\log d\to0$.
- **What is not covered.** Points at which the velocity vanishes to higher order, where the process leaves after a power of the dimension and not after a logarithm. Points with a second eigenvalue whose real part is also $\mu$, such as a pair of complex ones. And processes that come near to a second unstable point after the first, which [[bakhtin2011noisy]] treats for diffusions in the time scale of the logarithm.

> [!notation]
> - $\alpha_1$ — a rate at which the state relaxes to the unstable point.
