---
type: result
summary: For a one-hidden-layer ReLU network with an L1-penalized readout, the barrier between two points of a sublevel set is O(m^{-1/(d-1)}) for d≥2 and the sublevel set is connected for d=1 once m≥4.
rigor: proved
kind: theorem
provenance: published
source: "[[baturin2026approximation]]"
locator: "Theorem 5.5"
assumes: ["[[One-hidden-layer ReLU network with a bounded first layer and an L1-penalized readout]]", "[[A convex loss globally Lipschitz in the logit]]", "[[Finite second moment of the data distribution]]", "[[Width above a threshold]]"]
independent-of: [target, initialization, algorithm]
supports: ["[[The low-loss region of a trained network is one connected component]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Mode connectivity]]", "[[Loss landscape]]"]
uses: ["[[Connecting curve between two parameter vectors]]"]
review: draft
---

Consider the network and objective $F_m$ of [[One-hidden-layer ReLU network with a bounded first layer and an L1-penalized readout]], with inputs of [[Finite second moment of the data distribution|finite second moment]] and a data loss satisfying [[A convex loss globally Lipschitz in the logit]]. For a level $\tau$, let
$$U_m(\tau)=\{\theta:F_m(\theta)\le\tau\}$$
be the sublevel set of the width-$m$ objective, let $e(m)=\min_\theta F_m(\theta)$ and $e_\infty=\lim_{m\to\infty}e(m)$, and let the sublevel thickening be
$$\mathfrak{b}_m(\tau)=\sup_{\theta_1,\theta_2\in U_m(\tau)}\inf_{\gamma}\left(\max_{s\in[0,1]}F_m(\gamma(s))-\tau\right)_+,$$
the smallest excess above $\tau$ that suffices to join every two points of $U_m(\tau)$ by a [[Connecting curve between two parameter vectors|continuous path]] in parameter space. Then, for every level $\tau>e_\infty$, under [[Width above a threshold]]:
- if $d\ge2$, there are constants $M_\tau<\infty$ and $C_\tau<\infty$ such that for every $m\ge M_\tau$,
$$\mathfrak{b}_m(\tau)\le C_\tau\,m^{-1/(d-1)};$$
- if $d=1$, $\mathfrak{b}_m(\tau)=0$ for every $m\ge4$, so every sublevel set of the objective is path connected.

```quote
Let $\lambda>e_{\infty}$. If $n\geq 2$, there are constants $M_{\lambda}<\infty$ and $C_{\lambda}<\infty$ such that, for every $m\geq M_{\lambda}$ and every pair

$$\vartheta_{m}^{A},\vartheta_{m}^{B}\in\Omega_{m}(\lambda),$$

there is a continuous path $\gamma_{m}$ joining them with

$$\max_{t\in[0,1]}F_{m}(\gamma_{m}(t))\leq\lambda+C_{\lambda}m^{-1/(n-1)}.$$

(17)

Equivalently,

$$\mathfrak{b}_{m}(\lambda)=O(m^{-1/(n-1)}).$$

The constant is uniform over the endpoints.
If $n=1$, then

$$\mathfrak{b}_{m}(\lambda)=0\qquad\text{for every }m\geq 4.$$
```

> [!notation]
> - $\tau$ — the loss level whose sublevel set is considered.
> - $U_m(\tau)$ — the sublevel set of the width-$m$ objective at level $\tau$.
> - $e(m)$ — the minimum of the width-$m$ objective.
> - $e_\infty$ — the limit of $e(m)$ as $m$ grows.
> - $\mathfrak{b}_m(\tau)$ — the sublevel thickening: the largest excess above $\tau$ needed to join a pair of points of the sublevel set.
> - $C$ — the constant multiplying the width rate at level $\tau$, written $C_\tau$.
> - $M$ — the width threshold above which the bound holds at level $\tau$, written $M_\tau$.
> - $q$ — a reference width smaller than $m$.

## Proof

The source proves the result through Theorem 4.2 and the compression estimates of Section 5. Lemma 5.6 gives $e(q)-e_\infty=O(q^{-1/2})$; for $d\ge2$, Lemma 5.2 covers the active sphere and merges clusters to compress the two endpoints to a reference width, and the Lipschitz bridge of Lemma 4.1 plus monotone sphericalization gives the barrier bound for every pair in the sublevel set. For $d=1$, Lemma 5.4 compresses every finite-width network to at most two active neurons without increasing the objective, so $e(2)=e_\infty$ and the path stays inside the sublevel set once $m\ge4$. The moving-level rates are Corollaries 5.7 to 5.9.

## Remarks

- The source writes the input dimension as `n` and the level as `\lambda`; this note writes $d$ and $\tau$, because the wiki uses $n$ for the number of examples and $\lambda$ for the strength of a penalty. The source's penalty strength `\kappa` is $\lambda$ here, and its sublevel set `\Omega_m(\lambda)` is $U_m(\tau)$.
- For any bounded sequence $\tau_m\ge e(m)$, Corollary 5.7 gives $\mathfrak{b}_m(\tau_m)\to0$ for $d\ge2$ and $\mathfrak{b}_m(\tau_m)=0$ for $d=1$ and $m\ge4$; Corollary 5.9 gives the rate $\mathfrak{b}_m(\tau_m)=O(m^{-1/(d+1)})$ for $d\ge2$.
- This is a special case of [[The low-loss region of a trained network is one connected component]]: it proves that the sublevel set is connected exactly only for one input dimension and $m\ge4$, and under further conditions (one hidden layer, first-layer weights in the unit ball, an L1 penalty on the readout, and a convex globally Lipschitz loss in the logit) shows that the loss barrier between any two points of a sublevel set vanishes as the width grows. It is the expected risk on a distribution, not a finite-sample training loss, and says nothing about deep networks or about paths found by training.
- [[A single-hidden-layer ReLU network is asymptotically connected]] proves an analogous asymptotic statement for the squared oracle risk with gap $O(m^{-1/d})$; the present theorem extends the loss to convex globally Lipschitz losses in the logit and gives the sharper fixed-level rate $O(m^{-1/(d-1)})$ and exact one-dimensional connectivity.
