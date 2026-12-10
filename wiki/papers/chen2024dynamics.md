---
type: paper
title: "On the dynamics of three-layer neural networks: initial condensation"
authors: ["Zheng-An Chen", "Tao Luo"]
year: 2024
venue:
arxiv: "2402.15958"
doi:
summary: The asymptotic dynamics of gradient descent in three-layer networks, shown to blow up in finite time and to condense under a final-stage condition, and related to the low-rank bias of deep matrix factorization.
review: draft
---

## What it shows

- Models the leading-order gradient-flow dynamics of a three-layer network under small Gaussian initialization, and shows that under a blow-up initial-data condition (Assumption 1) its effective dynamics undergoes **finite-time blow-up** of the energy $E = a^\top W^{[2]} W^{[1]} v$ (Theorem 1), which is unlike the two-layer case.
- Defines a **condensed solution** as one in which the projection $c_i$ of the innermost weights onto the target direction diverges for every unit (Definition 1), and proves that under a **final-stage condition** (Assumption 2) the effective dynamics has one: its Theorem 3 is stated for every index $i$, while its Proposition 3 partitions the indices into a non-empty class whose $c_i$ diverges and aligns and a class whose $c_i$ stays finite, without the paper reconciling the two.
- Explores the association between initial condensation and the **low-rank bias** of deep matrix factorization, and the possibility that a narrow network is embedded in a wider one (Appendix A).

> [!notation]
> - $E$ — the energy of the effective dynamics: $E = a^\top W^{[2]} W^{[1]} v$.
> - $a$ — the output weight vector of the three-layer network.
> - $c_i$ — the projection of the innermost layer weight onto the target direction: $c_i = (W^{[1]}v)_i$.
> - $v$ — the target direction: the normalized $\sum_i y_i x_i$ of the training sample.

## Limits

- The condensation result is for the **effective dynamics** obtained from the small-initialization limit of a three-layer network, not for the full finite-width gradient descent (Sections 3.2, 4).
- It relies on the final-stage condition (Assumption 2), which experiments support but the paper notes is hard to establish in general (Section 4), and on the blow-up initial-data condition (Assumption 1), which holds with probability one, and without which the paper's example shows the dynamics may not blow up (Remark 1, Example 1).
- The paper states Theorem 3 for every index $i$ (every $c_i$ diverges, by Definition 1), while Proposition 3 partitions the units into a non-empty diverging class and a class whose $c_i$ stays finite; the paper does not reconcile the two.
- The blow-up is a property of the effective model; whether the real three-layer network blows up is not settled here.