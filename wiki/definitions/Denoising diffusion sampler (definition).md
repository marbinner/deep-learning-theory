---
type: definition
kind: procedure
summary: "The procedure that generates a sample by integrating the time reversal of the Ornstein–Uhlenbeck process from the standard Gaussian, with the score replaced by an estimate at each step."
axis: [algorithm, initialization]
source: "[[chen2023sampling]]"
locator: "Section 2.1, Eq. (2.9)"
review: draft
---

**Denoising diffusion sampling** generates a sample by running a noising process forward in time and then integrating its time reversal, with the score of the noised data distribution replaced by an estimate. The forward process is the Ornstein–Uhlenbeck process

$$\mathrm{d}\xi_\tau = -\xi_\tau\,\mathrm{d}\tau + \sqrt{2}\,\mathrm{d}Z_\tau , \qquad \xi_0 \sim q ,$$

whose law at time $\tau$ is $q_\tau$, and whose stationary distribution is the standard Gaussian $\mathcal{N}(0, I_d)$. The sampler runs on the same clock in the reverse direction, so that its state at time $\tau$ is the one that the forward process reaches at time $T - \tau$: it starts at $\tau = 0$ from $\mathcal{N}(0, I_d)$ rather than from $q_T$, and integrates

$$\mathrm{d}\xi_\tau = \{\xi_\tau + 2\,s_\tau(\xi_\tau)\}\,\mathrm{d}\tau + \sqrt{2}\,\mathrm{d}Z_\tau$$

from $\tau = 0$ to $\tau = T$, where $s_\tau$ estimates the score $\nabla\log q_{T-\tau}$ of the noised data distribution. The law of the sampler's state at time $\tau$ is $\hat q_\tau$, and its output is the distribution $\hat q_T$.

In practice the reverse process is discretized: with step size $h = T/N$ the interval $(\tau_k, \tau_{k+1}]$ is traversed with the score frozen at its value at $\tau_k$, where $\tau_k = kh$. Because the drift is then linear in the state, the step can be integrated in closed form and the next iterate is Gaussian given the previous one.

```quote
In order to approximately implement the reverse SDE (2.5), we first replace the score function $\nabla\ln q_{T-t}$ with the estimate $s_{T-t}$.
Then, for $t\in[kh,(k+1)h]$ we freeze the value of this coefficient in the SDE at time $kh$. It yields the new SDE

$\displaystyle\mathrm{d}X^{\leftarrow}_{t}$
$\displaystyle=\{X^{\leftarrow}_{t}+2\,s_{T-kh}(X^{\leftarrow}_{kh})\}\,\mathrm{d}t+\sqrt{2}\,\mathrm{d}B_{t}\,,\qquad t\in[kh,(k+1)h]\,.$

(2.9)

Since this is a linear SDE, it can be integrated in closed form; in particular, conditionally on $X^{\leftarrow}_{kh}$, the next iterate $X^{\leftarrow}_{(k+1)h}$ has an explicit Gaussian distribution.

There is one final detail: although the reverse SDE (2.5) should be started at $q_{T}$, we do not have access to $q_{T}$ directly. Instead, taking advantage of the fact that $q_{T}\approx\gamma^{d}$, we instead initialize the algorithm at $X^{\leftarrow}_{0}\sim\gamma^{d}$, i.e., from pure noise.
```

> [!notation]
> - $q$ — the data distribution: the distribution that the sampler is meant to draw a sample from.
> - $\tau$ — time, from $0$ to $T$: the forward process runs on this clock, and the sampler runs on it in the reverse direction.
> - $T$ — the final time of the forward process, and of the samplers considered here.
> - $\xi_\tau$ — the state at time $\tau$, a point of $\mathbb{R}^d$.
> - $Z_\tau$ — a standard Brownian motion in $\mathbb{R}^d$.
> - $s_\tau$ — the score estimate that the sampler uses at its time $\tau$: an estimate of $\nabla\log q_{T-\tau}$.
> - $h$ — the step size of the discretization.
> - $N$ — the number of steps, $N = T/h$.

## Remarks

- The source writes the forward process as `\bar{X}_{t}` and its law as `q_{t}` on the clock of the forward process, and the algorithm's state as `X^{\leftarrow}_{t}` and its law as `p_{t}` on the clock of the reverse process; in its notation `X^{\leftarrow}_{t}` is `\bar{X}_{T-t}`. This note writes the sampler's clock as $\tau$ and its law as $\hat q_\tau$, so that $q_\tau$ keeps the meaning of the forward process at time $\tau$ throughout the wiki's notes on diffusion.
- The initialization is part of the procedure and is not a property of the score estimate: the reverse process should start at $q_T$, which is not available, and the distance between $q_T$ and the standard Gaussian is the $\mathrm{e}^{-T}$ term of [[The total variation distance of the diffusion sampler is bounded by its score error]].
- What the procedure leaves open is the score estimate $s_\tau$. Any function of the right shape may be used; the results state a condition on its error, [[L2-accurate score estimate]].
- The forward process is stated for the unit noise scale: the source fixes the time-rescaling function to one (`g \equiv 1`) and notes that the time-rescaled Ornstein–Uhlenbeck process is also common but does not treat it.