---
type: definition
kind: object
summary: A chart summarises the outputs of internal sites as a state, an intervention family reaches a subset of states, and a mechanism hypothesis predicts a scalar readout from the state.
source: "[[kadu2026what]]"
locator: "Section 2, and Section 1"
review: draft
---

Fix a model and $k$ internal sites. A **patching chart** summarises their outputs as a state $z \in \mathcal{Z}$ and records behaviour by a scalar readout $\chi$, a logit difference. Each intervention $q$ in an intervention family $Q$ produces a state $z(q)$, and the family's reachable set is

$$\mathcal{R}_Q := \{z(q) : q \in Q\}.$$

A **mechanism hypothesis** is a function $h : \mathcal{Z} \to \mathbb{R}$ that predicts the readout, and a **mechanism class** $\mathcal{M}$ is a linear space of the hypotheses the analyst is willing to consider. Two hypotheses are told apart by $Q$ exactly when they disagree somewhere on $\mathcal{R}_Q$. For two sites the chart is a coordinate system for the pair, written $(a, v)$ for the output coordinates of the upstream site $U$ and the downstream site $V$.

```quote
Fix a model and $k$ internal sites. A chart summarises their outputs as a state $z\in\mathcal{Z}$, and a scalar readout $y$ records behaviour; throughout, $y$ is a logit difference. Each intervention $q$ in an intervention family (or design) $Q$ produces a state $z(q)$, and together these form the family’s reachable set $R_{Q}=\{z(q):q\in Q\}$. A mechanism hypothesis is a function $f:\mathcal{Z}\to\mathbb{R}$ that predicts the readout. A hypothesis here is coarser than an algorithm: two algorithms that make the same predictions in the chart count as one. Functions that agree on finitely many states can differ arbitrarily elsewhere, so we fix a mechanism class $\mathcal{F}$: a linear space of the hypotheses the analyst is willing to consider. Two hypotheses can then be told apart by $Q$ exactly when they disagree somewhere on $R_{Q}$, that is, when their difference is not zero there.
```

> [!notation]
> - $z$ — the state of the sites in the chart.
> - $\mathcal{Z}$ — the state space of the chart.
> - $\chi$ — the scalar readout, a logit difference; the source writes `y`.
> - $q$ — one intervention.
> - $Q$ — an intervention family, or design.
> - $\mathcal{R}_Q$ — the reachable set of the family $Q$: the states $z(q)$ that its interventions produce; the source writes `R_Q`.
> - $h$ — a mechanism hypothesis: a function from states to the readout; the source writes `f`.
> - $\mathcal{M}$ — a mechanism class: a linear space of hypotheses; the source writes `\mathcal{F}`.
> - $U$, $V$ — the upstream and downstream sites of a two-site chart; the source writes `A` and `B`.
> - $a$, $v$ — the chart coordinates of the upstream site $U$ and the downstream site $V$; the source writes `a` and `b`.

## Remarks

The source calls the function a mechanism hypothesis and notes that it is coarser than an algorithm, because two algorithms that make the same predictions in the chart count as one. The source writes the readout as `y` and a hypothesis as `f`; this note uses $\chi$ and $h$ to keep $y$ for a label and $f$ for a model. The source writes the mechanism class as `\mathcal{F}` and the reachable set as `R_Q`; this note uses $\mathcal{M}$ and $\mathcal{R}_Q$ to keep $\mathcal{F}$ for the function class and $R$ for the risk. The chart depends on the model and on the coordinates chosen for the sites, and a statement about a blind space is relative to both.
