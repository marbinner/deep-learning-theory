---
type: definition
kind: procedure
family: schedule
summary: "The learning rate set to a power of the step number, the stepsizes that stochastic approximation theory considers."
axis: algorithm
source: "[[ge2019step]]"
locator: "Section 3.1, Theorem 1; Section 4, Equations 5–6"
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

**Polynomial decay** is the family of learning-rate schedules that set the rate at step $t$ to a power of the step, $\eta_t \propto 1/t^{\alpha}$: [[ge2019step]] write its members as those of the form

$$\eta_t = \frac{a}{b + t^{\alpha}},$$

with $a, b > 0$ and $\alpha \in [0.5, 1]$ (Section 3.1), and call them the stepsizes "considered stochastic approximation theory". The cifar-10 experiment of Section 4 uses the one-parameter form $\eta_t = \eta_0/(1 + \gamma\, t^{\alpha})$, in which $\eta_0$ is the starting rate and $\gamma > 0$ the decay factor, at its two exponents: the $O(1/t)$ scheme $\eta_t = \eta_0/(1 + \gamma t)$ and the $O(1/\sqrt{t})$ scheme $\eta_t = \eta_0/(1 + \gamma \sqrt{t})$ (Equations 5 and 6), which its Table 2 names by the rates $O(1/t)$ and $O(1/\sqrt{t})$ and by the equations (5) and (6). The source proves that for streaming least squares under its assumptions 3 and 4 there are problem instances on which the final iterate of SGD with any scheme of the family is off the minimax rate $\sigma^{2}d/T$ by $\Omega(\kappa)$ in the strongly convex case, for $T \geq \kappa^{4/3}$, and by $\Omega(\sqrt{T}/\log T)$ in the smooth one, for any fixed $T > 1$ (Theorem 1, Section 3.1); and that on a residual network trained on CIFAR-10 both polynomial schemes lose to the exponential decay (Section 4, Table 2). The source writes the decay factor `b`; this note writes it $\gamma$, as the entry of the [[Exponential decay]] does, because `b` is the bias vector in [[Notation for data and models]].

```quote
This section begins by showing that there exist problem instances where polynomially decaying stepsizes considered stochastic approximation theory (Robbins and Monro, 1951; Polyak and Juditsky, 1992) i.e., those of the form [...] are significantly suboptimal (by a factor of the condition number of the problem, or by [...] in the smooth case) compared to the statistical minimax rate (Kushner and Clark, 1978). [...] Our experiments are based on grid searching for the best learning rate decay scheme on the parametric family of learning rate schemes described above (5),(6),(7); [...]
```

> [!notation]
> - $\eta_0$ — the learning rate at step $0$; the source writes it `η_0`.
> - $\gamma$ — the decay rate of the schedule; the source writes it `b`.
> - $\alpha$ — the exponent of the step number; the source writes it `α`.
> - $T$ — the number of iterations SGD is run for; the source writes it `T`.
> - $a$ — the amplitude of the stepsize in the source's form $\frac{a}{b+t^{\alpha}}$; the source writes it `a`.
> - $\kappa$ — the condition number of the least squares problem; the source writes it `κ`.

In the formula $\frac{a}{b+t^{\alpha}}$ of Section 3.1, `$a$` is a positive constant of the source and `$b$` is the decay factor it writes `b`, which this note writes $\gamma$; the source's statements cover `$a, b \geq 0$`, and the entry's `$\gamma > 0$` is the positive part of that.

## Remarks

- The family is broader than the two schemes the source trains with: Section 3.1 states the sub-optimality of every scheme of the form $\frac{a}{b+t^{\alpha}}$ with `$a, b > 0$` and $\alpha \in [0.5, 1]$, Theorem 1 states its lower bounds for all `$a, b \geq 0$` in that exponent range, and the cifar-10 experiment trains only the two members of Equations 5 and 6 (Section 4, Table 2). Table 1's columns are the final iterate's rate under each schedule; the averaged iterate appears in the caption only as the usual way the minimax rate is achieved.
- The source calls these the stepsizes "considered stochastic approximation theory" (Section 3.1): iterate averaging with polynomially decaying stepsizes does achieve minimax rates, which the source says without restriction to one case (line 72 of the source), and the sub-optimality it proves is of SGD's final iterate, not of the averaged iterate.
- The schedule family has two properties, `warmup` and `decay`, and both are left out. `warmup` needs a yes or no, and the paper never mentions a warmup: it gives the rate by the formula of Section 3.1 alone and says nothing about a rising phase or about the step the rate starts at, so the entry leaves the property empty rather than answer for a rule the source does not state. `decay` is left out because the family's values list how the rate falls — constant, step, linear, cosine, inverse-square-root, exponential, stable-then-decay — and no value names a power-law fall with an exponent the reader chooses; the two schemes the source trains with are those of Equations 5 and 6, $O(1/t)$ and $O(1/\sqrt{t})$ (Table 2), and the source's Table 1 caption states the family as $\eta_t \propto 1/t^{\alpha}$ for appropriate $\alpha \in [0.5, 1]$ (Table 1), so filling in either value would state one member of that range as the entry.
- The entry's name follows the source's: its Section 3.1 is titled "Suboptimality of polynomial decay schemes", and its Table 1 caption describes "Polynomial decay schedules" (Table 1). The Power scheduler of [[shen2024power]] sets the rate by a power law in the number of tokens trained so far rather than the step number, and is a scheduler of a different kind. The [[Granite 4.0-H-Small]] entry says its sources give the schedule "as a power scheduler in the first two stages" and names no paper for it; this entry links [[shen2024power]] as a scheduler of that name that works on the number of tokens rather than on the step, not as the one those sources mean.