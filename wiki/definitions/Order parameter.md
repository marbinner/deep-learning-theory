---
type: definition
kind: quantity
summary: "A macroscopic average over the configurations of a system, such as an overlap or a magnetization, whose value characterizes its state."
source: "[[zdeborova2016statistical]]"
locator: "Section VI.4.1, Eqs. (190) and (191)"
review: draft
---

An **order parameter** is a macroscopic average over the configurations of a system — an overlap between two configurations, a magnetization, the fraction of frozen spins — whose value characterizes the state of the system and changes when it crosses a phase transition. It replaces a configuration of many variables by a few numbers, and the quantities that matter in the thermodynamic limit are functions of these.

In the inference problems that [[zdeborova2016statistical]] reviews, the configuration is the signal, and the order parameters of the linear estimation problem are the correlation between the estimate and the signal and the self-correlation of the estimate:

$$\mu=\mathbb{E}\left[\hat\theta_j\,\theta_j^\star\right],\qquad \nu=\mathbb{E}\left[\hat\theta_j^{2}\right],$$

the expectation being over the signal and the measurements, where $\hat\theta_j$ is entry $j$ of the estimate and $\theta_j^\star$ the corresponding entry of the signal (Section VI.4.1).

```quote
where we defined the order parameters $m$ and $q$ as the average
correlation between the estimator $a$ and the ground-truth signal $s$,
and as a self-correlation for the estimator $a$, respectively.
```

> [!notation]
> - $\mu$ — the order parameter of the correlation between the estimate and the signal. The source writes it `m`, which is the width in this wiki.
> - $\nu$ — the order parameter of the self-correlation of the estimate. The source writes it `q`, which is an overlap in the replica method.

## Remarks

- The source writes the estimator of one entry of the signal `` `a` ``, the entry of the signal `` `s` ``, and the two order parameters `` `m` `` and `` `q` ``; this note writes them $\hat\theta_j$, $\theta_j^\star$, $\mu$ and $\nu$, in the notation of the rest of this wiki.
- The order parameters of a two-layer network trained on teacher-generated data are the matrices of overlaps of its weights with the teacher's, [[order parameters of a teacher-student model]], and those of the replica calculation are the overlaps between replicas, [[replica overlap]].
- The source's two order parameters coincide in the Bayes-optimal case, which it writes `` `q=m` ``, the Nishimori condition of that problem (Section VI.4.1). That is a property of one setting and not of the definition.
- An order parameter is a quantity and not a condition on the setup: it is what a statement about the state of the system is phrased in, and the value it takes is what the statement predicts.