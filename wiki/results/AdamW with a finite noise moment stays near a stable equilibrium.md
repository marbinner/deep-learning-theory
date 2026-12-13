---
type: result
summary: Under a moment bound of order 2q on the sampled gradient of stochastic AdamW, conditional on the full state entering a ball around a stable equilibrium, it leaves a larger ball over a horizon T with probability at most C(1+T)eta^(q-1).
rigor: proved
kind: theorem
provenance: published
source: "[[wang2026residence]]"
locator: "Section 3.1, Theorem 1(a)"
assumes: ["[[AdamW]]", "[[The AdamW state field]]", "[[The sampled gradient of AdamW has a bounded moment of order between one and two]]", "[[AdamW is run with a fixed small step size and an independent draw at every step]]", "[[The equilibrium of the AdamW state field is locally asymptotically stable]]", "[[The objective is locally regular near the equilibrium]]"]
independent-of: [data, target, architecture, regime]
uses: ["[[The AdamW state field]]"]
about: "[[Convergence of Adam]]"
review: draft
---

Under a moment bound of order $2q$ on the sampled gradient, with the exponent $q$ between one and two, and step sizes bounded by $\eta$, the full state of [[AdamW]] — position and both moment estimates together — that has entered a ball of radius $\delta$ around a locally asymptotically stable equilibrium $e$ of the [[The AdamW state field]] stays within a ball of radius $r$ over any accumulated-time horizon $\mathcal{T} \ge 1$ except with probability at most

$$C(1+\mathcal{T})\,\eta^{q-1},$$

conditional on the entry event, where the constant $C$ depends on neither the entry index nor the horizon. Constant step sizes are allowed; the convergence side of the theorem additionally needs the step powers to be summable.

```quote
#### Theorem 1 (Conditional local residence and convergence) .

Fix $\lambda\geq 0$ and a locally asymptotically
stable equilibrium $e=(x_{e},m_{e},v_{e})\in U$ of $f_{\lambda}$.
Suppose Assumption 1 holds on a
neighborhood $V_{x}$ of $x_{e}$, with moment exponent $p$, and the
deterministic schedules satisfy Assumption 2.
For every $r>0$ there are $\delta\in(0,r)$ and constants
$T_{0},C,\rho_{0}>0$ with the following property.
Whenever $\rho_{\eta}\leq\rho_{0}$, the following bounds hold
for every deterministic index $N$ with $t_{N}\geq T_{0}$, where
$E_{N}:=\{\|z_{N}-e\|\leq\delta\}$:

- (a)

Residence over a finite horizon.
For every accumulated-time horizon $H\geq 1$,

$$\mathbb{P}\,\Bigl(\sup_{t_{N}\leq t\leq t_{N}+H}\|\bar{z}(t)-e\|\geq r\,\Bigm|\,\mathcal{F}_{N}\Bigr)\leq C(1+H)\eta^{p-1},\qquad\text{a.s. on }E_{N}.$$

(9)
```

> [!notation]
> - $\bar z$ — the interpolation of the full state: the piecewise-affine path through the states $z_n$ at the accumulated times $t_n$.
> - $E_N$ — the entry event: the full state is within $\delta$ of the equilibrium at the step $N$.
> - $N$ — the entry index: the step at which the run is known to have entered the neighborhood of the equilibrium.
> - $\delta$, $r$ — the two radii: the entry radius and the residence radius, with the entry radius the smaller.
> - $C$ — a constant that may change from line to line in the source; here one that depends on $r$, $e$, $\lambda$ and the local model data but not on $N$ or $\mathcal{T}$.
> - $c$ — a positive constant of the exponential residence bound of the source's Theorem 3: the failure probability there is at most $C(1+\mathcal{T})\mathrm{e}^{-c/\eta}$, with $c$ set by the bound on the gradients.
> - $\mathcal{T}$ — the accumulated-time horizon: the length of the window over which the run is required to stay near the equilibrium, written `H` by the source; the wiki's `H` is the Hessian, so the horizon carries a different letter here.
> - $\kappa$ — the exponent of a polynomial residence window: the window has length $\eta^{-\kappa}$ in accumulated time.
> - $\rho_0$ — the smallness threshold on the refinement parameter, the step-size bound plus the memory-rate error, that the theorem assumes; see [[AdamW is run with a fixed small step size and an independent draw at every step]].

## Remarks

- The failure probability grows only linearly in the horizon $\mathcal{T}$ and vanishes as a power of the step size: for windows of length $\eta^{-\kappa}$ with $\kappa < q-1$ it tends to zero, so the run resides near the equilibrium over windows polynomial in $1/\eta$ with high probability. The exponent $q-1$ cannot in general be improved: the source's Example 1 builds, for every exponent between one and two, a noise law on which residence over such windows fails with probability tending to one whenever $\kappa > q-1$, the failure happening through the second-moment estimate while the position stays near equilibrium.
- The bound is conditional on entry at a prescribed late index and places no condition on how the run started; the unconditional version, with entry from zero-initialized moments, needs the global assumptions of the source's Theorem 2, whose logarithmic-window bound carries the weaker exponent $(q-1)/2$.
- The result concerns the full state, not the loss alone: a rare large gradient sample can end residence by moving the second-moment estimate far from its equilibrium value even when the position barely moves.
- The moment condition permits unbounded gradients but excludes noise with no finite second moment ([[The sampled gradient of AdamW has a bounded moment of order between one and two]]); with gradients bounded almost surely near the equilibrium the same conclusion holds with an exponentially small failure probability $C(1+\mathcal{T})\mathrm{e}^{-c/\eta}$ over every horizon $\mathcal{T} \ge 1$, for a constant $c$ that depends on the bound on the gradients (the source's Theorem 3).
- The source calls the convergence side of Theorem 1 an AdamW lock-in estimate in the sense of Borkar (2002) and Kamal (2010).
- The objective enters this result only near the equilibrium: the moment bound holds on a neighborhood of it and the stability is of the state field built from the objective there, and nothing is assumed of the loss away from that neighborhood. The source's unconditional results do assume more of the objective — its global regularity, its coercivity and its isolated critical points — to reach the equilibrium neighborhood from the start ([[The objective is smooth near its critical points and its critical values are isolated]], [[The objective is coercive]]); this note claims none of that.