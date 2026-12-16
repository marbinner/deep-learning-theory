---
type: definition
kind: object
axis: [data, target]
summary: A task whose input is an initial state and a sequence of operators applied repeatedly to the running state, and whose target is the final state.
source: "[[liang2026beyond]]"
locator: "Section 3.2"
review: draft
---

A **sequential composition task** gives an initial state $s_0$ followed by a sequence of $h$ operator tokens $a_1,\ldots,a_h$. Each operator applies a transition to the running state, so $s_k = T_{a_k}(s_{k-1})$ for $k=1,\ldots,h$, and the target is the final state $s_h$. The model observes the initial state and the operators; intermediate states $s_1,\ldots,s_{h-1}$ are not supervised. The source instantiates the family with polynomial iteration, finite-state composition and knowledge-graph traversal.

```quote
All three task families instantiate the same sequential-composition
problem. An example contains an initial state $s_{0}$ followed by $H$
operator tokens,

$$[s_{0},o_{1},\ldots,o_{H}],\qquad s_{k}=T_{o_{k}}(s_{k-1}),\quad k=1,\ldots,H,$$

which induce the trajectory

$$s_{0}\xrightarrow{o_{1}}s_{1}\xrightarrow{o_{2}}\cdots\xrightarrow{o_{H}}s_{H}.$$

The model observes only the initial state and operators, and is trained
to predict the final state $s_{H}$. Intermediate states
$s_{1},\ldots,s_{H-1}$ are available only for analysis and receive no
training supervision.
```

> [!notation]
> - $s_k$ — the state after $k$ operator transitions; $s_0$ is the initial state.
> - $a_k$ — the $k$-th operator token; the source writes it `o_k`, which is the little-o symbol in the wiki.
> - $h$ — the number of operator tokens; the source writes it `H`, which is the Hessian in the wiki.
> - $T_{a_k}$ — the transition applied by operator $a_k$.

## Remarks

- The source names the three instantiations polynomial iteration, finite-state composition (FSC) and knowledge-graph traversal (KG), and lists their state spaces and transition families in Table 1.
- The target is the final state only; the ground-truth trajectory is available to the experimenter for mechanistic analysis but receives no training loss (Section 3.2).
