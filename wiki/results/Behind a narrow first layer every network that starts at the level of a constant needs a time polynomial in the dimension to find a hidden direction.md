---
type: result
summary: "Gradient flow on the expected loss from a start no worse than a constant finds a hidden direction of a Gaussian input only after a time that is a power of the input dimension over the width of the first layer, whatever follows that layer."
rigor: proved
kind: theorem
provenance: original
author: "Unpublished manuscript \"Seven laws of learning dynamics\"; proofs written out by Claude Opus 5.6"
date: "2026-12-25"
experiment: price-of-a-hidden-direction
assumes: ["[[Isotropic Gaussian covariates]]", "[[Label whose mean depends on one hidden direction]]", "[[First layer with fewer units than input coordinates]]", "[[Start no worse than the best constant prediction]]", "[[Gradient flow on the population loss]]", "[[No explicit regularization]]"]
about: ["[[Information exponent]]", "[[Online learning dynamics in teacher-student models]]"]
models: ["[[Single-index models]]"]
independent-of: [regime]
review: draft
---

**Setting.** The inputs are [[Isotropic Gaussian covariates|standard Gaussian]] in $\mathbb{R}^d$, and the [[Label whose mean depends on one hidden direction|mean of the label is $g(\langle w^\star,x\rangle)$]] for a unit vector $w^\star$. Let $h_j$ be the Hermite polynomials with $\mathbb{E}\,h_j(z)^2=1$ for $z\sim\mathcal{N}(0,1)$, and $\alpha_j=\mathbb{E}[g(z)h_j(z)]$. The [[Information exponent (definition)|information exponent]] is $\kappa\ge2$: $\alpha_j=0$ for $1\le j<\kappa$, and $\alpha_\kappa\ne0$. The network is any function [[First layer with fewer units than input coordinates|$f(x;\theta)=F(Wx;\vartheta)$ of the output of its first layer]], $W\in\mathbb{R}^{m\times d}$. The risk is $R(\theta)=\frac12\mathbb{E}(f(x;\theta)-y)^2$, and the best constant prediction has the risk $R_{\mathrm{c}}=\frac12\operatorname{Var}y$.

Two numbers describe what the first layer sees at time $t$ and could see at best. The overlap $\rho_t\in[0,1]$ is the length of the projection of $w^\star$ onto the span of the rows of $W_t$. Half the variance of the mean label is $V=\frac12\operatorname{Var}g(z)$. Let $\varsigma>0$ be the smallest singular value of $W_0$ and

$$T^\star=\frac{(\kappa-1)^{2\kappa-2}}{\kappa^{2\kappa}}\;\frac{\varsigma^2}{V}\;\rho_0^{-2(\kappa-1)} .\tag{1}$$

**Theorem.** Let the training be [[Gradient flow on the population loss|gradient flow on the risk]], [[No explicit regularization|without a penalty]], from a [[Start no worse than the best constant prediction|start with $R(\theta_0)\le R_{\mathrm{c}}$]].

1. *The bound.* For every $t<T^\star$

$$\rho_t<\frac{\kappa}{\kappa-1}\,\rho_0\qquad\text{and}\qquad R(\theta_t)\ge R_{\mathrm{c}}-V\Bigl(\frac{\kappa}{\kappa-1}\,\rho_0\Bigr)^{2\kappa}.$$

If $\rho_0=0$, then $W_t=W_0$ and $R(\theta_t)\ge R_{\mathrm{c}}$ at all times.

2. *Any training of the other layers.* The same holds if only $W$ follows the gradient of the risk, while $\vartheta$ moves in any way that does not raise the risk. It may even be optimal at every moment.
3. *Momentum.* If the parameters follow $\ddot\theta_t+\gamma_t\dot\theta_t+\nabla R(\theta_t)=0$ from rest, with any friction $\gamma_t\ge0$, then part 1 holds for all $t<\sqrt{T^\star/2}$.
4. *Classification.* Let the label be one of finitely many classes, with probabilities $\mathbb{P}(y=c\mid x)=p_c(\langle w^\star,x\rangle)$ and frequencies $\pi_c>0$, and $R$ the expected [[Cross-entropy loss|cross-entropy loss]]. Then parts 1 to 3 hold with the entropy of the frequencies for $R_{\mathrm{c}}$, with $V=\sum_c\operatorname{Var}p_c(z)/\pi_c$, and with $\kappa$ the lowest degree $j\ge1$ at which some $p_c$ has a Hermite coefficient that is not zero, if it is at least two.
5. *The bound cannot be improved by more than a factor of about two.* For every $\kappa\ge2$ there is a neuron, trained as in part 2 from a unit weight vector, that raises its overlap from $\rho_0$ to any fixed value below one within the time $\bigl(\frac14(\frac{\kappa}{\kappa-1})^{2\kappa-1}+o(1)\bigr)T^\star$ as $\rho_0\to0$. The factor is $2$ for $\kappa=2$, $1.90$ for $\kappa=3$, and falls to $\mathrm{e}^2/4=1.85$.

**What it says about the dimension.** If the law of $W_0$ is the same after every rotation of the inputs, then $\mathbb{E}\,\rho_0^2=m/d$. So $\rho_0^2\le\frac{m}{\delta d}$ with probability at least $1-\delta$, and then

$$T^\star\ \ge\ \frac{(\kappa-1)^{2\kappa-2}}{\kappa^{2\kappa}}\,\frac{\varsigma^2}{V}\,\Bigl(\frac{\delta d}{m}\Bigr)^{\kappa-1}.\tag{2}$$

With independent random weight vectors of length of order one, $V$ of order one, and $m$ a small part of $d$, $\varsigma$ is of order one too. Then every network behind such a first layer waits for a time of order at least $(d/m)^{\kappa-1}$.

> [!notation]
> - $z$ — a standard Gaussian variable. $z'$ is a second one, independent of $z$.
> - $h_j$ — the normalized Hermite polynomials.
> - $\alpha_j$ — the Hermite coefficients of $g$.
> - $\kappa$ — the information exponent.
> - $R_{\mathrm{c}}$ — the risk of the best constant prediction.
> - $\rho_t$ — the overlap at time $t$: the length of the projection of the hidden direction onto the span of the rows of $W_t$. $\rho$ is that of one matrix $W$.
> - $V$ — half the variance of the mean label, or its analogue for classes.
> - $\varsigma$ — the smallest singular value of the first layer at the start.
> - $T^\star$ — the time before which nothing is found.
> - $\gamma_t$ — the friction at time $t$.
> - $c$ — a class, $p_c$ its probability as a function of the coordinate along the hidden direction, and $\pi_c$ its frequency.
> - $\delta$ — a number between 0 and 1.

## Proof

The proof has two parts. What is hard to see is worth little, and to see more the first layer has to travel. The time to travel is at least the squared distance over the gain.

**What an overlap is worth.** Let $W$ have linearly independent rows, let $\rho$ be its overlap, and let $P$ be the orthogonal projection onto the span of its rows. Knowing $Wx$ is the same as knowing $Px$. For $\rho>0$ write $\langle w^\star,x\rangle=\rho z+\sqrt{1-\rho^2}\,z'$ with $z=\langle Pw^\star,x\rangle/\rho$. Then $z$ is a function of $Px$, $z'$ is independent of $Px$, and both are standard Gaussian. The identity $\mathbb{E}[h_j(\rho z+\sqrt{1-\rho^2}\,z')\mid z]=\rho^jh_j(z)$ gives

$$\mathbb{E}[y\mid Wx]=\sum_{j}\alpha_j\rho^jh_j(z),\qquad\operatorname{Var}\mathbb{E}[y\mid Wx]=\sum_{j\ge\kappa}\alpha_j^2\rho^{2j}\le\rho^{2\kappa}\operatorname{Var}g(z).$$

This also holds for $\rho=0$. The output of the network is a function of $Wx$, so its risk is at least that of $\mathbb{E}[y\mid Wx]$:

$$R(\theta)\ \ge\ \tfrac12\operatorname{Var}y-\tfrac12\operatorname{Var}\mathbb{E}[y\mid Wx]\ \ge\ R_{\mathrm{c}}-V\rho^{2\kappa}.\tag{3}$$

**How far the first layer has to travel.** Let $\Delta=\lVert W_t-W_0\rVert$ (Frobenius norm) be less than $\varsigma$. Then the rows of $W_t$ are linearly independent too, and we claim

$$\rho_t\le\rho_0+\Delta/\varsigma.\tag{4}$$

Let $P_0$ and $P$ be the projections onto the spans of the rows of $W_0$ and $W_t$. A unit vector in the first span is $q=W_0^\top\beta$ with $\lVert\beta\rVert\le1/\varsigma$, and $(I-P)q=(I-P)(W_0-W_t)^\top\beta$, so $\lVert(I-P)P_0\rVert\le\Delta/\varsigma<1$. The two spans have the same dimension, and for such spans $\lVert(I-P_0)P\rVert=\lVert(I-P)P_0\rVert$ if one of the two is less than one. Now let $q$ be a unit vector in the second span with $\langle q,w^\star\rangle=\rho_t$. Then $\rho_t=\langle P_0q,w^\star\rangle+\langle(I-P_0)q,w^\star\rangle\le\rho_0+\Delta/\varsigma$.

**Time is at least distance squared over gain.** In parts 1 and 2 the risk falls at least at the rate $\lVert\dot W_t\rVert^2$. By the Cauchy–Schwarz inequality

$$\lVert W_t-W_0\rVert^2\le t\int_0^t\lVert\dot W_{t'}\rVert^2\,\mathrm{d}t'\le t\,\bigl(R(\theta_0)-R(\theta_t)\bigr)\le t\,\bigl(R_{\mathrm{c}}-R(\theta_t)\bigr).\tag{5}$$

**Parts 1 and 2.** Let $\rho_0>0$ and $D=\varsigma\rho_0/(\kappa-1)$. This is at most $\varsigma$. Let $T$ be the first time at which $\lVert W_T-W_0\rVert=D$. Before $T$, (4) gives $\rho_t<\rho_0+D/\varsigma=\frac{\kappa}{\kappa-1}\rho_0$, and (3) the bound on the risk. At $T$ itself $\rho_T\le\frac{\kappa}{\kappa-1}\rho_0$: by (4) if $D<\varsigma$, and if $D=\varsigma$ because then $\kappa=2$, $\rho_0=1$ and the right side is two. So (3) gives $R(\theta_T)\ge R_{\mathrm{c}}-V(\frac{\kappa}{\kappa-1}\rho_0)^{2\kappa}$, whatever $\vartheta$ does at that moment, and (5) at the time $T$ says

$$T\ \ge\ \frac{D^2}{V(\frac{\kappa}{\kappa-1}\rho_0)^{2\kappa}}=T^\star .$$

If there is no such time, the bounds hold for all $t$. Now let $\rho_0=0$. As long as $\Delta_t=\lVert W_t-W_0\rVert<\varsigma$, (5), (3) and (4) give $\Delta_t^2\le tV(\Delta_t/\varsigma)^{2\kappa}$. So $\Delta_t$ is either zero or at least $(\varsigma^{2\kappa}/(tV))^{1/(2\kappa-2)}$. It is continuous and starts at zero, so it stays there, and (3) gives the rest.

**Part 3.** The energy $\frac12\lVert\dot\theta_t\rVert^2+R(\theta_t)$ does not grow and starts at $R(\theta_0)$. So $\lVert\dot W_t\rVert^2\le2(R_{\mathrm{c}}-R(\theta_t))$, which before $T$ is at most $2V(\frac{\kappa}{\kappa-1}\rho_0)^{2\kappa}$. Hence $D\le T\sqrt{2V}\,(\frac{\kappa}{\kappa-1}\rho_0)^{\kappa}$, which is $T\ge\sqrt{T^\star/2}$. If $\rho_0=0$, let $\bar\Delta_t$ be the largest distance up to the time $t$. Then $\bar\Delta_t\le t\sqrt{2V}\,(\bar\Delta_t/\varsigma)^\kappa$ as long as $\bar\Delta_t<\varsigma$, and again $\bar\Delta_t$ cannot leave zero.

**Part 4.** Only (3) changes. The expected cross-entropy of a function of $Wx$ is at least the conditional entropy of the label given $Wx$. That is $R_{\mathrm{c}}$ less the mean divergence of the class probabilities $\bar p_c=\mathbb{P}(y=c\mid Wx)$ from the frequencies. The divergence is at most the chi-squared divergence, so

$$R_{\mathrm{c}}-R(\theta)\le\mathbb{E}\sum_c\frac{(\bar p_c-\pi_c)^2}{\pi_c}=\sum_c\frac{\operatorname{Var}\bar p_c}{\pi_c}\le V\rho^{2\kappa},$$

where the last step is the one above for each $p_c$ in the place of $g$.

**Part 5.** Let $y=\sqrt{2V}\,h_\kappa(\langle w^\star,x\rangle)$, and $f(x)=a\,h_\kappa(\langle w,x\rangle)$ with $\lVert w\rVert=1$ at the start. Let $s=\langle w^\star,w\rangle/\lVert w\rVert>0$. This is the overlap. As long as $\lVert w\rVert=1$, $\mathbb{E}[h_\kappa(\langle w,x\rangle)\,h_\kappa(\langle w^\star,x\rangle)]=s^\kappa$, so the best output weight is $a=\sqrt{2V}s^\kappa$. With it $f(x)=\mathbb{E}[y\mid\langle w,x\rangle]$, and the risk is $R=V(1-s^{2\kappa})$. The start is no worse than a constant. Let $a$ be the best at every moment and let $w$ follow the gradient. Then the risk falls at the rate $\lVert\dot w\rVert^2$, as part 2 asks. The error $f-y$ has the mean zero given $\langle w,x\rangle$, so the derivative of the risk in the direction of $w$, which is $\mathbb{E}[(f-y)\,a\langle w,x\rangle h_\kappa'(\langle w,x\rangle)]$, is zero. The gradient is therefore orthogonal to $w$, $\lVert w\rVert=1$ throughout, and

$$\dot s=2\kappa V s^{2\kappa-1}(1-s^2).$$

The time from $\rho_0$ to a fixed $s_1<1$ is $\frac1{2\kappa V}\int_{\rho_0}^{s_1}\frac{\mathrm{d}s}{s^{2\kappa-1}(1-s^2)}=\frac{1+o(1)}{4\kappa(\kappa-1)V}\rho_0^{-2(\kappa-1)}$. Here $\varsigma=1$, and the quotient of this time and $T^\star$ is $\frac14(\frac{\kappa}{\kappa-1})^{2\kappa-1}(1+o(1))$. With $k=\kappa-1$ the power is $(1+\frac1k)^{2k+1}$, which falls to $\mathrm{e}^2$. $\blacksquare$

> [!notation]
> - $P$ — the orthogonal projection onto the span of the rows of the first layer. $P_0$ is that at the start.
> - $\Delta$ — the distance of the first layer from its start in the Frobenius norm. $\Delta_t$ is that at time $t$, and $\bar\Delta_t$ the largest up to then.
> - $D$ — the distance that the first layer has to travel before its overlap can have grown by the factor $\kappa/(\kappa-1)$.
> - $T$ — the first time at which it has.
> - $q$ — a unit vector in the span of the rows of the first layer.
> - $\beta$ — the coefficients of $q$ in the rows.
> - $\bar p_c$ — the probability of a class given what the first layer computes.
> - $a$, $s$ — the output weight of the neuron, and the cosine of the angle between its weight vector and the hidden direction.
> - $s_1$ — a value of that cosine.

## Remarks

- **Time and samples.** The time is that of gradient flow on the expected loss: the learning rate times the number of steps. It is not a number of examples, and the theorem gives no lower bound on that. The exponent $\kappa-1$ is the one in the number of examples that [[Online SGD recovers a rank-one parameter at a sample size set by the information exponent|online SGD on the sphere]] needs, but there it comes from the noise. Without noise, a neuron whose output weight stays of order one has $\dot s\propto s^{\kappa-1}$ and needs a time of order $d^{(\kappa-2)/2}$ only, or $\log d$ for $\kappa=2$. Here the output is small as long as nothing is found, and this lowers the pull by another factor $s^\kappa$.
- **The start matters.** The proof needs $R(\theta_0)\le R_{\mathrm{c}}$, because a start with a higher loss can pay for travel by removing its own output. An excess $R(\theta_0)-R_{\mathrm{c}}$ is added to the gain in (5), and the bound becomes $\varsigma^2\rho_0^2(\kappa-1)^{-2}/\bigl(R(\theta_0)-R_{\mathrm{c}}+V(\frac{\kappa}{\kappa-1}\rho_0)^{2\kappa}\bigr)$. So it keeps its order only if the excess is at most of the order $V\rho_0^{2\kappa}$, and a random output that is merely small is not enough. [[Which layer of a ReLU neuron starts larger decides whether it finds a hidden direction in logarithmic or polynomial time]] shows how much difference this makes.
- **What the bound does not cover.** *Wide first layers*, with a number of units of the order of $d$, see a constant part of the hidden direction from the start, and the network behind such a layer can find it in a time that does not depend on $d$. *Weight decay* shortens the first layer, and a short weight vector turns quickly. *Adaptive steps*, as in Adam, enlarge small gradients, and (5) fails. A fixed symmetric positive definite preconditioner divides the time by at most its largest eigenvalue. *Short or nearly parallel weight vectors* at the start have a small $\varsigma$, and the bound is then small as well.
- **How far trained networks are from it.** The bound is attained up to a factor of two by a neuron made for the task. In the experiment below, small networks with one or two hidden layers behind the first need between 20 and 130 times $T^\star$, from one random start each. Other random starts gave between about 10 and 160 times.
- **Where it comes from.** The theorem and the idea of the proof are Law 7 of *Seven laws of learning dynamics*, an unpublished manuscript that was given to this wiki on 25 December 2026. It comes with proofs in Lean 4, which were not compiled here. The proof above was written for this page.
- **What was known.** The power is not new. For one direction on the sphere and a free function of its coordinate, trained together, Lemma 6 of [[pillaudvivien2025joint]] shows that the time has the order $\rho_0^{-2(\kappa-1)}$ from both sides. For an orthonormal first layer and the best function of its output at every moment, Theorem 3.25 of [[bietti2023learning]] gives a time of at most the order $d^{\kappa-1}$ from a random start, and Lemma D.3 there bounds the growth of the overlap from above, which gives the same order from below. Theorem 2.1 of [[simsek2024learning]] is the case of fixed output weights and the correlation loss, where the output does not have to grow first, with $d^{\kappa/2-1}$ for $\kappa\ge3$ and $\log d$ for $\kappa=2$. The step (5), that time is at least distance squared over gain, is the speed limit in Section 2.2 of [[seroussi2023speed]], and Theorem 5 of [[leroy2026rescaling]] applies it to the turning of single neurons. For every network behind the first layer, Theorem 6 of [[barzilai2026limitations]] has the order $(d/m)^{\kappa-1}$ for the number of steps of one-pass SGD with the correlation loss, up to logarithms and under a condition on the gradients. New in the manuscript, as far as we could find, are the bound on the time of gradient flow for every network behind the first layer and every training of it, its constant with a factor of about two, momentum, and classes.
- **The counterpart in samples.** [[Plain SGD on the correlation loss makes no progress for about d to the information exponent minus one steps, at any polynomial width]] gives the exponent $\kappa-1$ for the number of steps with one fresh example each, for two-layer networks with fixed output weights. Theorem 6 of its source, [[barzilai2026limitations]], extends this to every network $F(Wx;\vartheta)$ with bounded gradients, under a condition on the noise of the gradients. There the obstacle is the noise of the examples, and here it is the small gain. Neither statement implies the other.
