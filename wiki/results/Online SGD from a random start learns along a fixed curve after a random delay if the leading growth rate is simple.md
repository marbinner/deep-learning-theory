---
type: result
summary: "From random weights the overlaps of online SGD leave an unstable point along a curve that a random amplitude selects: one of two curves if the leading growth rate is simple, after a delay whose spread does not shrink with the dimension."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: random-delay-of-learning
assumes: ["[[Isotropic Gaussian covariates]]", "[[Smooth loss of a fixed number of input projections]]", "[[Gaussian weight vectors of about unit length]]", "[[Uninformative solution of the overlap equation that ends at a linearly unstable point]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[Dimension tending to infinity]]"]
proof-uses: ["[[A process with small steps leaves an unstable point along a curve that a random amplitude selects]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Online learning dynamics in teacher-student models]]", "[[Computational cost of weak recovery]]", "[[Information exponent]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]", "[[Teacher-student setup]]", "[[Single-index models]]"]
review: draft
---

The inputs are [[Isotropic Gaussian covariates|standard Gaussian]]. The loss on one example depends on $x$ through [[Smooth loss of a fixed number of input projections|the projections $h=U^\top x$]] on a fixed number of vectors, the columns of $U$. Some of them are trained. The others, such as those of a teacher, are fixed, linearly independent, and have inner products that do not depend on $d$. The loss may also depend on a random number that is independent of the input and has moments of every order, such as label noise. The gradient of the loss in the projections and its derivatives grow at most like a polynomial in the projections and this number. No other parameters are trained. Let $\gamma(h)$ be the gradient of the loss in $h$, with zeros in the fixed columns, $J$ the diagonal matrix with a one for each trained column, and $\lambda\ge0$ a penalty. [[One-pass SGD]] with the learning rate $\eta=c_\eta/d$, $c_\eta>0$, is

$$U_{k+1}=U_k(I-\eta\lambda J)-\eta\,x_k\,\gamma(U_k^\top x_k)^\top .$$

The trained vectors start [[Gaussian weight vectors of about unit length|as independent draws]] from $\mathcal{N}(0,I_d/d)$. The overlaps are $G_k=U_k^\top U_k$. Their closed equation is $\frac{\mathrm{d}\bar G_t}{\mathrm{d}t}=F(\bar G_t)$ with

$$\begin{aligned}F(G)={}&-\mathbb{E}\bigl[N\gamma(N)^\top+\gamma(N)N^\top\bigr]+c_\eta\,\mathbb{E}\bigl[\gamma(N)\gamma(N)^\top\bigr]\\&-\lambda(JG+GJ),\qquad N\sim\mathcal{N}(0,G).\end{aligned}$$

As $d\to\infty$ the overlaps of a random start tend to $\bar G_0$, in which the trained vectors have length one and are orthogonal to each other and to the fixed ones. From there the equation [[Uninformative solution of the overlap equation that ends at a linearly unstable point|goes to a point $G_\circ$ that is unstable at the rate $\mu$]], and stays there. We assume that the curves that leave $G_\circ$ at this rate exist for all time. They do if the mean of $\lVert\gamma(N)\rVert^2$ is bounded over all $G$. An example is the squared loss for a bounded activation with bounded derivatives, a bounded target and label noise of finite variance.

**1. The path of a run.** The overlaps $G_k$ satisfy the conditions of [[A process with small steps leaves an unstable point along a curve that a random amplitude selects]], with the starting deviation and the noise written out below. So with $T_d=\frac{\log d}{2\mu}$ and random matrices $\Xi_d$ that converge in law

$$G_{\lfloor t/\eta\rfloor}=\bar G_t+\psi\bigl(\mathrm{e}^{\mu(t-T_d)}\,\Xi_d\bigr)-G_\circ+o(1)\tag{1}$$

in probability, uniformly for $t\le T_d+\tau_1$ with any fixed $\tau_1$. If the curves end at points at which all growth rates are negative, then (1) holds uniformly for $t\le d^a$ for every $a$, that is, for any polynomial number of steps. If $\mu$ is a simple eigenvalue, that is, if one deviation grows faster than all others, there are two curves. $\Xi_d$ is then one random number: its sign selects the curve, and its size sets the delay.

**2. How long the closed equation holds.** Started from the actual overlaps $G_0$ of a run, the closed equation follows the run up to $\delta d\log d$ steps for every $\delta<\frac1{2\mu c_\eta}$. At the time $T_d+\tau$, for any fixed $\tau$, the two differ by an amount of order one, unless the noise adds nothing to $\Xi$.

**3. One neuron and one direction.** Let one neuron $f(w^\top x)$ be trained on half the squared error, with labels $y=f_\star(w^{\star\top}x)+\nu$ from an even function $f_\star$, a unit vector $w^\star$ and independent noise $\nu$ of mean zero. The overlaps are $q=\lVert w\rVert^2$ and $s=w^\top w^\star$. Without $s$ the equation is one equation for $q$, and we assume that from $q=1$ it goes to a point $q_\circ>0$ with a negative derivative of its velocity there. Let $Z\sim\mathcal{N}(0,q_\circ)$ and $Z_\star\sim\mathcal{N}(0,1)$ be independent. Then the condition is $\mu>0$ for

$$\mu=\mathbb{E}\bigl[f''(Z)\bigr]\ \mathbb{E}\bigl[(Z_\star^2-1)f_\star(Z_\star)\bigr]-\frac{c_\eta}{2q_\circ}\,\mathbb{E}\bigl[(f(Z)-f_\star(Z_\star)-\nu)^2f'(Z)^2\bigr] .\tag{2}$$

There are two curves, which are mirror images in $s$. Let $\varsigma_t$ be the overlap $s$ on the one with $\varsigma_t\,\mathrm{e}^{-\mu t}\to1$ as $t\to-\infty$. The amplitude is a number $\Xi$, which is Gaussian with mean zero and variance

$$\mathbb{E}\,\Xi^2=\mathrm{e}^{2\int_0^\infty(g_t-\mu)\mathrm{d}t}\Bigl(1+c_\eta\int_0^\infty\mathrm{e}^{-2\int_0^tg_\tau\mathrm{d}\tau}\ \mathbb{E}\bigl[\gamma^2Z_\star^2\bigr]_t\,\mathrm{d}t\Bigr),\tag{3}$$

where $g_t$ is the growth rate of a small $s$ and $\mathbb{E}[\gamma^2Z_\star^2]_t$ the mean at the time $t$ of the solution without $s$, with the gradient $\gamma=(f(Z)-f_\star(Z_\star)-\nu)f'(Z)$. If $\varsigma$ reaches a level $\ell_0>0$ for the first time at $t_0$, with a positive slope, then the time at which $\lvert s\rvert$ reaches it in a run is

$$\frac{\log d}{2\mu}+t_0-\frac1\mu\log\lvert\Xi\rvert\tag{4}$$

up to an error that tends to zero in law. One unit of time is $d/c_\eta$ steps. The last term is random and its law does not depend on $d$. Its standard deviation is $\frac{\pi}{2\sqrt2\,\mu}$, whatever the noise and the learning rate are, except through $\mu$.

> [!notation]
> - $U_k$ — the matrix of the trained and the fixed vectors after $k$ steps.
> - $h$ — the projections of an input on these vectors.
> - $\gamma$ — the gradient of the loss in the projections, with zeros for the fixed vectors.
> - $J$ — the diagonal matrix with a one for each trained column of $U$ and a zero for each fixed one.
> - $G_k$ — the matrix of the inner products $U_k^\top U_k$. $\bar G_t$ is the solution of the closed equation from $\bar G_0$.
> - $N$ — a Gaussian vector with the covariance matrix $G$.
> - $F$ — the velocity of the overlaps in the closed equation.
> - $\mu$ — the largest growth rate of a small deviation at the uninformative point $G_\circ$.
> - $T_d$ — the time at which an overlap of the size of a random one has grown to order one.
> - $\Xi$ — the amplitude with which a run leaves the uninformative point. $\Xi_d$ is that of one run.
> - $\psi$ — the map from an amplitude to a point on the curve that leaves the uninformative point with it.
> - $\tau_1$, $\tau$, $t_0$ — times.
> - $a$, $\delta$ — positive numbers.
> - $f_\star$ — the function of the teacher.
> - $w^\star$ — the unit vector of the teacher.
> - $\nu$ — label noise.
> - $q$, $s$ — the squared length of the neuron and its inner product with $w^\star$. $q_\circ$ is the squared length at the uninformative point.
> - $Z$ — the projection of an input on the neuron, without overlap. $Z_\star$ is that on the teacher.
> - $\varsigma_t$ — the overlap on the curve that leaves the uninformative point.
> - $g_t$ — the growth rate of a small overlap at the time $t$ of the solution without overlap.
> - $\ell_0$ — a level of the overlap.

## Proof

**The conditions of the general theorem.** Let $\mathcal{Z}$ be the set of positive semidefinite matrices whose block for the fixed vectors is the given one. It is closed and convex, and its interior are the positive definite ones. One step changes the overlaps by $\eta$ times

$$-h\gamma^\top-\gamma h^\top+c_\eta\frac{\lVert x\rVert^2}d\gamma\gamma^\top-\lambda(JG_k+G_kJ)+\eta\bigl(\lambda^2JG_kJ+\lambda(Jh\gamma^\top+\gamma h^\top J)\bigr).$$

*(a)* Given $U_k$, the vector $h$ is Gaussian with the covariance matrix $G_k$. $\lVert x\rVert^2$ is the sum of the squared length of the projection of $x$ on the span of the columns, whose moments are bounded, and an independent chi-squared variable. So $\frac1d\lVert x\rVert^2$ is one up to a variable whose moments of every order are at most $Cd^{-1/2}$, and up to $C/d$ if it is averaged with a function of $h$. As $\gamma$ grows at most like a polynomial, the mean of the change is $F(G_k)$ up to $C/d$, uniformly for bounded $G_k$. All moments of the noise are bounded there. Its covariance matrix tends to that of $-N\gamma^\top-\gamma N^\top+c_\eta\gamma\gamma^\top$ with $N\sim\mathcal{N}(0,G_k)$, which is continuous in $G_k$.

*(b)* Times $\sqrt d$, the inner products of the trained vectors with the fixed ones are jointly Gaussian. Those of different trained vectors are independent, and those of one trained vector have the inner products of the fixed vectors as their covariance matrix. The inner products of the trained vectors with each other, minus the identity matrix and times $\sqrt d$, converge to independent Gaussian variables with variance one off the diagonal and two on it, and their second moments are bounded. The first group depends on a fixed number of coordinates of the trained vectors, in a suitable basis. These coordinates change the second group by $O(d^{-1/2})$ only, so the two groups are independent in the limit.

*(c)* The means in $F$ are of the form $\mathbb{E}\,u(N)$, where $u$ has two continuous derivatives of polynomial growth. On the segment between two matrices in $\mathcal{Z}$ such a mean has the derivative $\frac12\mathbb{E}\langle\nabla^2u(N),G'-G\rangle$, which is continuous in the matrix. So $F$ has a continuous derivative on $\mathcal{Z}$ and is Lipschitz on compact parts. In the interior the density of $N$ is a smooth function of $G$, so $F$ is smooth there. By integration by parts $F(G)=-G\,Q-Q^\top G+A$ with $Q=\mathbb{E}\,\gamma'(N)^\top+\lambda J$ and a positive semidefinite $A=c_\eta\mathbb{E}\gamma\gamma^\top$. So along a solution

$$\bar G_t=M_{t,0}^\top\bar G_0M_{t,0}+\int_0^tM_{t,\tau}^\top A_\tau M_{t,\tau}\,\mathrm{d}\tau$$

with invertible matrices $M_{t,\tau}$. It stays positive semidefinite, and positive definite if it starts so, as $\bar G_0$ does. The rest of (c) and (d) is [[Uninformative solution of the overlap equation that ends at a linearly unstable point|the condition]]. If the mean of $\lVert\gamma(N)\rVert^2$ is bounded over all $G$, then by the inequality of Cauchy and Schwarz the derivative of the trace of the trained block is at most $C(1+\sqrt{\operatorname{tr}})-2\lambda\operatorname{tr}$. So the trace is finite at every time, and all curves exist for all time. This proves parts 1 and 2. In part 2 the time $\delta'\log d$ is $\delta'd\log d/c_\eta$ steps.

**Part 3.** Let $\gamma$ now be the number $(f(w^\top x)-y)f'(w^\top x)$. For $s=0$ the two projections are independent and $f_\star$ is even, so the velocity of $s$, $-\mathbb{E}[\gamma Z_\star]-\lambda s$, is zero. The change of $w^\star$ into $-w^\star$ does not change the training and turns $s$ into $-s$. So the velocity of $q$ is even in $s$ and that of $s$ is odd, and at $s=0$ the matrix of the derivatives of $F$ is diagonal. Its entries are the derivative of the velocity of $q$, which is negative at $q_\circ$, and the growth rate of $s$. The derivative of a mean $\mathbb{E}\,u(Z,Z_\star)$ in the covariance $s$ of $Z$ and $Z_\star$ is the mean of the mixed second derivative of $u$. For $u=-(f(Z)-f_\star(Z_\star))f'(Z)Z_\star$ at $s=0$ this gives the growth rate

$$\mathbb{E}[f''(Z)]\,\mathbb{E}\bigl[(Z_\star f_\star(Z_\star))'\bigr]-\mathbb{E}[(ff')'(Z)]-\lambda,\qquad\mathbb{E}\bigl[(Z_\star f_\star(Z_\star))'\bigr]=\mathbb{E}\bigl[Z_\star^2f_\star(Z_\star)\bigr].$$

The velocity of $q$ is zero at $q_\circ$: $-2\,\mathbb{E}[\gamma Z]+c_\eta\mathbb{E}[\gamma^2]-2\lambda q_\circ=0$. Integration by parts gives $\mathbb{E}[\gamma Z]=q_\circ\bigl(\mathbb{E}[(ff')'(Z)]-\mathbb{E}[f''(Z)]\,\mathbb{E}[f_\star(Z_\star)]\bigr)$. So $\mathbb{E}[(ff')'(Z)]+\lambda=\mathbb{E}[f''(Z)]\mathbb{E}[f_\star(Z_\star)]+\frac{c_\eta}{2q_\circ}\mathbb{E}[\gamma^2]$. Put this into the growth rate to get (2).

As the matrix of derivatives is diagonal along the whole solution without $s$, the matrix $\Pi_t$ of the general theorem maps a deviation to its component in $s$ times $\lim_{t'\to\infty}\exp(\int_t^{t'}g_\tau\mathrm{d}\tau-\mu t')$. The component of the start is standard Gaussian by (b). The component of the noise is $-\gamma Z_\star$, which has mean zero and variance $\mathbb{E}[\gamma^2Z_\star^2]$. This gives (3). By (1) the run reaches the level at the time at which $\varsigma$ at the place $t-T_d+\frac1\mu\log\lvert\Xi_d\rvert$ does, up to an error that tends to zero, because $\varsigma$ crosses it with a positive slope and is below it before. This is (4). The variance of the logarithm of the absolute value of a Gaussian variable is $\pi^2/8$. $\square$

> [!notation]
> - $\mathcal{Z}$ — the set of the overlap matrices.
> - $Q$, $A$ — the linear part of the closed equation, and the part that comes from the noise of single examples.
> - $M_{t,\tau}$ — the matrix that carries the linear part from time $\tau$ to time $t$.
> - $u$ — a smooth function of the projections.
> - $\Pi_t$ — the matrix that says what a deviation at the time $t$ adds to the amplitude.
> - $C$ — a constant that does not depend on the dimension.

## Remarks

- **What it says about training.** Suppose that $\mu$ is a simple eigenvalue, as in part 3. Then runs from different random weights go through the same curve in the space of the overlaps, or its counterpart on the other side, at different times. The differences between their learning curves at a given moment are of order one, but they come from one random number. From the plateau on, the curves of runs that leave on the same side, or on sides that are mirror images as in part 3, lie on top of each other after a shift in time. The way to the plateau is at the same time in all runs. An average of learning curves over seeds is therefore flatter than every single one, and becomes no sharper as $d$ grows. In units of the learning time itself, which is of order $\log d$, the spread shrinks, but only like $1/\log d$.
- **When there are more curves.** If several deviations grow at the same rate $\mu$, the direction of $\Xi$ is random too. This is so for a target with two directions of equal strength, and for several neurons with the same even activation and the same output weight. The runs then follow a family of curves, one for each direction, and no shift in time puts their overlaps on top of each other. Neurons that play the same part are not enough. If the activation is not even, the sum of their overlaps grows at another rate than the differences.
- **What the noise of single examples does to the start.** The equation is started with the overlap of the random weights, which is of size $d^{-1/2}$. The noise of the first $O(d)$ steps moves the overlap by an amount of the same size. So the closed equation started from the run's own weights gets the shape of $\lvert s\rvert$ right and misses its time by an amount that does not shrink with $d$. Let $p_0$ be the share of the start in (3), which is one over the bracket. The run learns earlier than this equation says, by $\frac1{2\mu}\log\frac1{p_0}$ on average, because the noise makes $\lvert\Xi\rvert$ larger. And in a share $\frac1\pi\arccos\sqrt{p_0}$ of the runs it ends on the other side, at $-s$.
- **What it does to the rate.** The closed equation holds the other effect of the noise, the second term of (2). In (2) the first term is the rate at which the cosine $s/\sqrt q$ grows under gradient flow on the population loss, at the length at which the neuron rests. The second is the rate at which the noise lowers the cosine, because it adds to the length and nothing to the overlap. This makes learning later by an amount in proportion to $\log d$. The penalty enters only through $q_\circ$.
- **The range of learning rates.** A learning rate at which $\mu$ changes its sign is an end of a range in which a random start is enough for the $d\log d$ law. The resting length depends on $c_\eta$ too, so $\mu$ need not fall with $c_\eta$, and such a point can be a lower end. If $\eta d\to0$, the noise adds nothing to $\Xi$, but its effect on $\mu$ still moves the learning time by the order of $\eta d\log d$.
- **What was known for online learning.** For online PCA with one strong direction, [[dey2026phase]] proves the critical number of steps and the law of the overlap around it: [[Online PCA from a random start finds the leading direction at a sharp multiple of d log d samples, with a random overlap in a window around it]]. That is (4) for this model, at one time after another. For two-layer networks [[biehl1996transient]] derives from the linearized closed equations that the plateau grows with $\frac{\log d}{2\mu}$ and that two starts differ by $\frac1\mu$ times the logarithm of the ratio of their deviations (Eqs. (11), (12) and (17)), without the noise of the steps and without a proof. [[benarous2021online]] proves that $d\log d$ examples, up to a further logarithm, are enough for a target of information exponent two when the noise is made small enough (Theorem 1.3), and that the path follows the population dynamics once the overlap is of order one (Theorem 3.2). [[benarous2022highdimensional]] derives the linear diffusion of the overlap near the start for tensor PCA (Proposition 3.4), and says that one could expect to join these pieces into a description over $O(d\log d)$ steps. [[arnaboldi2023escaping]] computes average learning times of phase retrieval with the random start. [[tan2023online]] derives the law of a small overlap with the noise of the steps as a heuristic that its proof does not use (Section 2.6). [[li2017diffusion]] derives a random time of the form $-\frac1\mu\log\lvert\text{Gaussian}\rvert$ for online PCA from a diffusion approximation (Eqs. (4.4) and (4.5)), without the random start. [[rangriz2026limit]] proves fluctuations of the overlaps of one neuron around the closed equation over a bounded time (Theorem 3.5), and shows that at an information exponent of two the uninformative point can attract or repel. For a target with the activation of the neuron, and without a penalty, its limit equations have the growth rate and the noise that enter (2) and (3).
- **What is new**, as far as we have found, is the statement for networks with a general smooth loss, for the path as a whole and up to any polynomial number of steps, and the lifetime of the closed equation. For one neuron, new are the law of the delay, targets that differ from the activation, and the form (2) of the growth rate, which reads it off at the resting length.
- **The mechanism is classical.** For processes with small noise near an unstable point it is well known: see the remarks in [[A process with small steps leaves an unstable point along a curve that a random amplitude selects]]. What is done here is to bring training into this form, with conditions that can be checked, and to compute the constants.
- **The experiment.** [[The learning time of a neuron from random starts varies by an amount that does not shrink with the dimension]] measures each of the numbers for a neuron that learns another.
- **What is not covered.** Targets for which $\mu\le0$. For one neuron and an information exponent above two, (2) gives $\mu<0$ at this learning rate. The uninformative point then attracts, and by the argument of part 3 of the general theorem a run stays near it for any polynomial number of steps. An escape after a power of $d$ steps needs a smaller learning rate ([[benarous2021online]]). Inputs that are not Gaussian: then the closed equation can still hold with an error of order $d^{-1/2}$ ([[Online SGD on sign-symmetric inputs with dependent coordinates keeps its overlaps near the solution of a closed equation]]), which is as large as the starting overlap, so that the law of $\Xi$ may change. Several rest points in a row, as when the neurons learn the directions of a teacher one after the other. Reused examples. See [[Lifetime of the closed equations for overlaps]].

> [!notation]
> - $p_0$ — the share of the variance of $\Xi$ that comes from the random start.
