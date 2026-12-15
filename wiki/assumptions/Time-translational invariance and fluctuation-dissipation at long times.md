---
type: assumption
summary: At long times the correlations and the response of the dynamics depend only on the time difference, and the two are linked by the fluctuation-dissipation relation of the inverse temperature of the noise.
axis: algorithm
source: "[[martin2026gradient]]"
locator: "Appendix F, Assumption 4"
review: draft
---

The dynamics has reached a stationary regime in which its statistical properties no longer drift with time: the correlation $C(t,t')$ of its noise and its response function $\mathcal{R}(t,t')$ converge, as $t' \to \infty$, to limits $C_{\mathrm{TTI}}(t-t')$ and $\mathcal{R}_{\mathrm{TTI}}(t-t')$ that depend only on the time difference, and the two limits are linked by the fluctuation–dissipation relation of the inverse temperature $\beta$ of the noise of the dynamics,

$$\delta(t)=\mathcal{R}_{\mathrm{TTI}}(t)-4\beta\int_{0}^{t}C_{\mathrm{TTI}}'(t-t')\,\mathcal{R}_{\mathrm{TTI}}(t')\,\mathrm{d}t'.$$

The source states the assumption for the high-dimensional equations of its Langevin dynamics on the regularized empirical loss, as the standard assumption of dynamical mean-field theory and generalized Langevin equations, and notes that its validity remains unclear in the regime of small sample complexity, where the dynamics keeps a strong dependence on the initialization.

```quote
Time-translational invariance (TTI) ensures that the correlation of the Gaussian process $\mathcal{G}$ and the memory kernel $R$ (in equation 23) depend only on time differences. It reflects that the dynamics has reached a stationary regime in which statistical properties no longer drift with time. [...] Fluctuation–dissipation relation links the covariance of the Gaussian process $\mathcal{G}$ to the memory kernel $R$ in a physically consistent manner, enforcing a balance between random forcing and dissipation that enables relaxation toward equilibrium.
```

> [!notation]
> - $\beta$ — the inverse temperature of the noise of the Langevin dynamics: the strength of the noise, at zero noise the gradient flow; the fluctuation–dissipation relation below is stated at this $\beta$.
> - $C(t,t')$ — the correlation of the Gaussian process that enters the high-dimensional equations of the dynamics at times $t$ and $t'$.
> - $\mathcal{R}(t,t')$ — the response of the dynamics at time $t$ to a perturbation at time $t'$; the source writes it `$R$`.
> - $\delta(t)$ — the Dirac delta: the identity the fluctuation–dissipation relation states between the response and the derivative of the correlation.

## Remarks

- The assumption says what the state of the dynamics is at long times, not how long that takes. A statement under it is a statement about the stationary regime of the dynamics, and not about a trajectory at a finite time.
- It is stronger than [[Langevin dynamics to equilibrium]] in naming the structure the equilibrium has — time-translational invariance and the fluctuation–dissipation relation at a stated inverse temperature — while that condition names only that the parameters are sampled from the equilibrium of the Langevin dynamics.
- The source checks the fluctuation–dissipation part of the assumption by consistency — integrating relation (231) yields equation (243), which "confirms the fluctuation–dissipation relation" (Appendix F.4) — and states that its validity in the regime of small sample complexity remains an open question (Appendix F.4.2).