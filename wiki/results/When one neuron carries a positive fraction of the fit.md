---
type: result
summary: "Above a threshold set by the initial weight distribution, one neuron absorbs the excess training signal and the limiting prediction on an orthogonal input stops increasing."
rigor: proved
kind: theorem
models: ["[[Two-layer network]]"]
assumes: ["[[Power units with random inverse weights]]", "[[Training examples symmetric along a single direction]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]", "[[Width tending to infinity at a fixed depth]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Two-layer network]]", "[[Neuron alignment and condensation]]", "[[Randomness of learned features at finite width]]"]
review: draft
---

If one neuron grows much larger than its neighbors, how much of the fitted function can it carry? Here the answer depends on how much probability the initialization puts near its largest possible weight.

Use [[Power units with random inverse weights|power units]] and [[Training examples symmetric along a single direction|training examples symmetric along a direction]] $u$. Train both layers by [[Gradient flow (definition)|gradient flow]] on half the average squared error with time scaled by $m$. Train to convergence at each width before taking $m\to\infty$.

Put $\nu=1/(h-1)$, $\beta=(h+1)/(h-1)$ and define the critical target scale from the law of one gap $D$,

$$\tau=\mathbb{E}D^{-\beta}.$$

It is finite exactly when $\kappa>\beta$. At any training input with nonzero label, let $J_m$ denote the largest fraction of the final prediction supplied by a single unit. The same unit attains the maximum on all these inputs. In probability,

$$J_m\longrightarrow
\begin{cases}
0 & T\leq \tau,\\
1-\tau/T & T>\tau.
\end{cases}$$

For $T>\tau$, every other individual share vanishes, even the second largest. Meanwhile the final prediction at the orthogonal probe $v$ converges in probability to

$$\mathbb{E}(D+s_\star)^{-\nu},$$

where $s_\star$ is the positive solution of $\mathbb{E}(D+s_\star)^{-\beta}=T$ if $T<\tau$ and zero otherwise. Thus **above the threshold the probe prediction is independent of target scale**, while the largest unit carries all the additional training signal.

For example, take $h=2$ and $\mathbb{P}(D\leq z)=z^6$ on $[0,1]$. Then $\tau=2$. At $T=3$ one unit supplies a third of the fit in the limit. The probe prediction tends to $6/5$ at every $T\geq2$.

**How fast does the limit appear?** Suppose $T>\tau$ and $\kappa>\beta+1$. Write $D_{(1)}$ for the smallest gap and $\omega_m=m^{-1/\kappa}$. The same random gap controls both leading corrections,

$$J_m=1-\frac{\tau}{T}-\frac{\beta}{T}\mathbb{E}[D^{-\beta-1}]D_{(1)}+o_{\mathbb{P}}(\omega_m),$$

$$f_\infty(v)=\mathbb{E}D^{-\nu}+\nu\mathbb{E}[D^{-\nu-1}]D_{(1)}+o_{\mathbb{P}}(\omega_m).$$

In the quadratic example at $T=3$ the corrections are $-3D_{(1)}$ and $3D_{(1)}/2$. The median minimum gap is $(1-2^{-1/m})^{1/6}$, about $0.094$ even at width one million. The leading correction to the share can therefore be comparable to the limiting share itself. These expansions give no numerical error guarantee at a fixed width.

> [!notation]
> - $\nu$ — exponent converting a gap to a weight.
> - $\omega_m$ — scale of the minimum gap. A term $o_{\mathbb{P}}(\omega_m)$ divided by $\omega_m$ tends to zero in probability.
> - $f_\infty$ — predictor after training to convergence at the given width.
> - $\beta$ — exponent converting a gap to a training contribution.
> - $D$ — one random gap from the initialization law.
> - $\tau$ — critical value of the target scale.
> - $J_m$ — largest single-unit share of a nonzero fitted label at width $m$.
> - $s_\star$ — limiting shift in the inverse powers of the weights.

```figure
id: single-neuron-share
title: When does the largest neuron carry a positive fraction?
about: For a gap distribution whose cumulative probability is a power of the gap on the unit interval, the critical target is the tail exponent divided by its excess over the training exponent. When that excess is nonpositive the threshold is infinite. The three curves show the limiting largest share for three activation powers.
x: target scale | 1 .. 6
y: limiting largest share | 0 .. 0.9
control: tail | gap exponent | 1.25, 1.75, 2.5, 4, 6, 10 | 6
series: quadratic | if(tail>3,max(0,1-tail/((tail-3)*x)),0)
series: cubic | if(tail>2,max(0,1-tail/((tail-2)*x)),0)
series: fifth power | if(tail>1.5,max(0,1-tail/((tail-1.5)*x)),0)
```

## Proof

**A common shift.** Along $w_j=\sqrt h\,a_j u+v$, set $Q=m^{-1}\sum_j a_j^{h+1}$. The prediction on input $x_i$ is $h^{h/2}Q(u^\top x_i)^h$. Substitution into the gradients and the symmetry condition on the inputs give

$$\dot a_j=\gamma h^h(T-Q)a_j^h,\qquad
\dot w_j=\sqrt h\,\dot a_j u.$$

Thus the relation persists by uniqueness. All inverse powers $a_j^{1-h}$ have the same derivative, so for a scalar $s$ decreasing from 2,

$$a_j=(D_j+s)^{-\nu},\qquad
Q=Q_m(s)=\frac1m\sum_j (D_j+s)^{-\beta},\qquad
\dot s=-(h-1)\gamma h^h(T-Q_m(s)).$$

Write $D_{(1)}<D_{(2)}<\cdots$ for the gaps in increasing order. They are distinct almost surely. At $s=2$ the average is below $1<T$. As $s$ decreases to $-D_{(1)}$ it increases strictly to infinity. The flow therefore converges to the unique root $s_m$ of $Q_m(s_m)=T$. This fits all labels. At any nonzero label the largest fraction is $(D_{(1)}+s_m)^{-\beta}/(mT)$. The probe reads the mean of the $a_j$ because $w_j^\top v=1$.

**Below the threshold.** The tail integral for $\mathbb{E}D^{-\beta}$ has integrand $\mathbb{P}(D^{-\beta}>z)\sim C z^{-\kappa/\beta}$ at infinity, proving the finiteness criterion. For each positive shift the law of large numbers gives $Q_m(s)\to\mathbb{E}(D+s)^{-\beta}$. When $T<\tau$, continuity and strict decrease give a positive root $s_\star$. Bracket it between two positive shifts and use convergence at both endpoints. Letting the bracket shrink gives $s_m\to s_\star$ in probability. The same brackets give the probe limit, and the largest summand stays bounded with probability tending to one.

**At and above the threshold.** Here $\tau$ is finite. Every fixed positive shift gives an expectation below $T$. Also $s_m>-D_{(1)}$ and the minimum gap tends to zero in probability. Hence $s_m\to0$ in probability.

The issue is whether a second nearly minimal gap can also carry a positive share. For either exponent $k=\nu$ or $k=\beta$ we claim

$$\frac1m\sum_{j=2}^m(D_{(j)}+s_m)^{-k}\longrightarrow\mathbb{E}D^{-k}
\quad\text{in probability}.$$

Let $\rho=D_{(1)}/D_{(2)}$. Conditional on the second gap having value $z$, the smallest is distributed as a single draw conditioned to be below $z$. This follows by applying the distribution function $F$ to the draws and ordering the resulting independent uniforms. For $0<\delta<1$ the conditional probability of $\rho>1-\delta$ is

$$1-\frac{F((1-\delta)z)}{F(z)}\longrightarrow1-(1-\delta)^\kappa
\quad\text{as }z\downarrow0.$$

The second gap tends to zero since the chance of fewer than two draws below any fixed positive cutoff tends to zero. Thus $(1-\rho)^{-k}$ is bounded in probability, by first taking the width large and then $\delta$ small.

For $j\geq2$, $D_{(j)}+s_m\geq(1-\rho)D_{(j)}$. The average from gaps below any cutoff is consequently bounded by that random factor times the empirical average of $D^{-k}$ restricted to those gaps. By integrability and Markov's inequality the latter is arbitrarily small in probability for sufficiently small cutoff. Above a fixed cutoff the shift changes the summands uniformly by a quantity tending to zero in probability. The law of large numbers there proves the claim. The same small-gap bound shows that even the largest remaining summand divided by $m$ vanishes.

The claim with $k=\beta$ leaves $T-\tau$ for the smallest gap in the training average. Its contribution to the probe is at most $(mT)^{\nu/\beta}/m$, tending to zero. The claim with $k=\nu$ therefore gives the stated probe limit. For the power distribution $F(z)=z^\kappa$, integration gives $\mathbb{E}D^{-k}=\kappa/(\kappa-k)$ whenever $k<\kappa$.

**Leading corrections.** For $z>0$, independence gives

$$\mathbb{P}(D_{(1)}>\omega_m z)=(1-F(\omega_m z))^m\longrightarrow\exp(-Cz^\kappa).$$

Thus both $D_{(1)}/\omega_m$ and its reciprocal are bounded in probability. The exact median in the example follows by setting the middle expression to one half. Since $J_m$ tends to a positive constant, $D_{(1)}+s_m=(mT J_m)^{-1/\beta}=o_{\mathbb{P}}(\omega_m)$.

For $k=\nu,\beta$, the unshifted average of $D^{-k}$ differs from its expectation by $o_{\mathbb{P}}(\omega_m)$. To see this, discard gaps below $\omega_m$. Their expected contribution is $O(\omega_m^{\kappa-k})=o(\omega_m)$. The retained average has variance at most

$$\frac{1}{m}\mathbb{E}\big[D^{-2k}\mathbf{1}_{D\geq \omega_m}\big]
=O\big(\omega_m^\kappa(1+|\log \omega_m|+\omega_m^{\kappa-2k})\big)=o(\omega_m^2).$$

Both estimates follow by summing over intervals with successive endpoints differing by a factor of two, using $F(z)=O(z^\kappa)$. Apply Markov's inequality to the discarded terms and Chebyshev's inequality to the rest. Dropping the minimum from the unshifted average also costs $o_{\mathbb{P}}(\omega_m)$ since $m^{-1}\omega_m^{-k}=o(\omega_m)$.

Apply the mean value theorem to the average over $j\geq2$, still divided by $m$, between shifts zero and $s_m$. At any intermediate shift its derivative tends in probability to $-k\mathbb{E}D^{-k-1}$ by the same cutoff argument as above with exponent $k+1<\kappa$. Substituting $s_m=-D_{(1)}+o_{\mathbb{P}}(\omega_m)$ gives the corrections. For the share, subtract the remaining units' average from $T$ and divide by $T$. For the probe, the omitted term is at most $(mT)^{\nu/\beta}/m=o(\omega_m)$.

> [!notation]
> - $Q$ — training prediction coefficient with the fixed activation factor removed, written $Q_m(s)$ at shift $s$.
> - $s$ — common shift in the inverse powers of the weights, with final value $s_m$.
> - $F$ — distribution function of an initial gap.
> - $\rho$ — smallest gap divided by the second smallest.
> - $\delta$ — distance from one used to bound the gap ratio.

## Remarks

The sample can have several distinct inputs, but the symmetry and initial directions keep the training predictions proportional to one fixed vector. This result describes concentration of contributions among units that already share a direction. It leaves open how the direction itself is learned.
