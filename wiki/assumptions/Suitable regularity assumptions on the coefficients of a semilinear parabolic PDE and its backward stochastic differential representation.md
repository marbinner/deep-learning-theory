---
type: assumption
summary: The source proves existence and uniqueness of the backward solution, and the relation between the equation and the diffusion, under suitable regularity assumptions on the coefficient functions, and spells none of them out.
axis: regime
source: "[[han2018solving]]"
locator: "Materials and Methods, BSDE Reformulation"
review: draft
---

A semilinear parabolic partial differential equation and the [[Backward stochastic differential equation]] that links it to the paths of a diffusion are read under **suitable regularity assumptions** on the coefficient functions: the drift $a$ and the diffusion coefficient $g$ of the forward diffusion and the driver $h$ of the backward equation, on a horizon $[0, T]$. The source states the assumption in this wording and names no condition more precise than that; it points to Pardoux & Peng 1992 and its references for the regularity under which the backward stochastic differential equation has a unique solution up to indistinguishability and for the relation itself.

> [!notation]
> - $a$ — the drift coefficient of the forward diffusion; the same meaning as in [[Backward stochastic differential equation]], not the drift of [[Ito diffusion]].
> - $g$ — the diffusion coefficient of the forward diffusion; the same meaning as in [[Backward stochastic differential equation]], not the diffusion coefficient of [[Ito diffusion]].
> - $h$ — the driver of the backward equation; the same meaning as in [[Backward stochastic differential equation]], not the driver of the semilinear parabolic equation above.
> - $\psi$ — the terminal condition of the partial differential equation, a known function of space; the same symbol and meaning as the terminal condition of the equation the assumption is stated for.
> - $T$ — the terminal time of the backward stochastic differential equation, the fixed final time at which the terminal condition is given.

```quote
Under suitable regularity assumptions on the coefficient functions $\mu$, $\sigma$, and $f$,
one can prove existence and up-to-indistinguishability uniqueness of solutions (cf., e.g., [8, 26]).
```

## Remarks

- The assumption is a named set of conditions rather than one condition on one part of the setup: the source gives no precise condition, and this note says what the source says, no more.
- The standard sufficient conditions in the literature are global Lipschitz continuity and linear growth of $a$, $g$ and $h$, but the source does not state them, and this note does not either.
- A statement that holds under this assumption holds whatever the dimension $d$, the terminal condition $\psi$ and the domain of the equation, so long as the coefficient functions meet the regularity the source points to.