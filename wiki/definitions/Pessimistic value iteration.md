---
type: definition
kind: procedure
summary: "An offline value-iteration algorithm that subtracts an uncertainty penalty from empirical Bellman backups and acts greedily on the pessimistic action values."
axis: [algorithm, objective]
source: "[[jin2020pessimism]]"
locator: "Section 4.1, Algorithm 1; Section 4.2, Algorithm 2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Pessimistic value iteration** (PEVI) is an offline value-based algorithm for an episodic Markov decision process with horizon $T$ and a dataset $D$ of $N$ trajectories. At each step $h$ from $T$ down to $1$, it forms an empirical Bellman backup $\widehat{\mathbb{B}}_h\widehat V_{h+1}$, subtracts an uncertainty quantifier $\Gamma_h(s,a)$ from it, clips the result to the valid action-value interval, and sets the policy to be greedy with respect to the pessimistic action values.

In its linear-MDP form, with feature map $\psi$, regularization $\lambda>0$ and scaling $\beta_{\mathrm{unc}}>0$, the backup uses the ridge-regression weights
$$\widehat b_h=\Lambda_h^{-1}\sum_{\tau=1}^{N}\psi(s_h^\tau,a_h^\tau)\bigl(r_h^\tau+\widehat V_{h+1}(s_{h+1}^\tau)\bigr),\qquad \Lambda_h=\sum_{\tau=1}^{N}\psi(s_h^\tau,a_h^\tau)\psi(s_h^\tau,a_h^\tau)^\top+\lambda I,$$
the penalty is $\Gamma_h(s,a)=\beta_{\mathrm{unc}}\bigl(\psi(s,a)^\top\Lambda_h^{-1}\psi(s,a)\bigr)^{1/2}$, the pessimistic action value is $\widehat Q_h(s,a)=\min\{\psi(s,a)^\top\widehat b_h-\Gamma_h(s,a),\,T-h+1\}^{+}$, and $\widehat V_h(s)$ is the expected value of $\widehat Q_h(s,\cdot)$ under the greedy policy $\widehat g_h(\cdot\mid s)$.

```quote
We consider a meta-algorithm, namely PEVI, which constructs an estimated Bellman operator $\widehat{\mathbb{B}}_{h}$ based on the dataset $\mathcal{D}$ so that $\widehat{\mathbb{B}}_{h}\widehat{V}_{h+1}:{\mathcal{S}}\times\mathcal{A}\to\mathbb{R}$ approximates $\mathbb{B}_{h}\widehat{V}_{h+1}:{\mathcal{S}}\times\mathcal{A}\to\mathbb{R}$. [...] By Equation (4.1), $\Gamma_{h}$ quantifies the uncertainty that arises from approximating $\mathbb{B}_{h}\widehat{V}_{h+1}$ using $\widehat{\mathbb{B}}_{h}\widehat{V}_{h+1}$, which allows us to develop the meta-algorithm (Algorithm 1).
```

> [!notation]
> - $D$ — the batch dataset of transitions.
> - $N$ — the number of trajectories.
> - $T$ — the horizon of the episode.
> - $h$ — a step index of an episode.
> - $s$ — a state of the MDP.
> - $\psi$ — the known feature map of the linear MDP.
> - $\beta_{\mathrm{unc}}$ — the scaling parameter of the uncertainty penalty.
> - $\Lambda_h$ — the regularized feature design matrix at step `h`.
> - $\widehat b_h$ — the ridge-regression coefficients of the empirical Bellman backup at step `h`.
> - $\widehat{\mathbb{B}}_h$ — the estimated Bellman backup operator at step `h`.
> - $\Gamma_h$ — the uncertainty quantifier at step `h`.
> - $\widehat Q_h$ — the pessimistic action-value estimate at step `h`
> - $\widehat g_h$ — the greedy policy with respect to `\widehat Q_h`.
> - $\tau$ — a trajectory index in the dataset.

## Remarks

- The source writes the coefficient vector as `\widehat{w}_{h}`, the horizon as `H` and the dataset as `\mathcal{D}`; this note writes them $\widehat b_h$, $T$ and $D$, because $w$ is the weight vector of a linear predictor, $H$ the Hessian and $\mathcal{D}$ the data distribution.
- The source's general meta-algorithm allows any uncertainty quantifier $\Gamma_h$ that upper-bounds the empirical Bellman error with high probability; the linear-MDP instantiation uses the feature-space penalty from ridge regression.