---
type: paper
title: "Hidden Gauge Controls Feature Specialization in ReLU Networks"
authors: ["Tongxi Wang"]
year: 2026
venue: "arXiv preprint"
arxiv: "2608.06766"
summary: "In a ReLU network with Gaussian inputs and a one-unit teacher, a conserved scale that the initial function does not show decides how fast a unit aligns with the teacher, and which of several identical units learns it."
review: draft
---

## What it shows

- **Section 3.1, Equation 4**: gradient flow on the population squared loss of a two-layer ReLU network without biases, where both layers learn at the same rate. The contribution of a unit to the function depends on $q = a \lVert w \rVert$ and on the direction of its input weights $w$. The balance $\delta = a^2 - \lVert w \rVert^2$ is conserved, and the function does not depend on it. The rate at which $q$ changes contains the factor $\sqrt{\delta^2 + 4 q^2}$, which is the same for $\delta$ and $-\delta$. The rate at which the direction turns contains $a / \lVert w \rVert$, which is not. The paper says that these are the equations of [[kunin2024get]] at equal learning rates.
- **Theorem 3.1**: one student unit, a teacher of one ReLU unit with a positive output weight and standard Gaussian inputs. The student starts with $q > 0$ and a direction that is neither the teacher's nor its opposite. It converges to the teacher for every $\delta$. The time until the cosine of the angle between the two is at least $1 - \varepsilon$ is of the order $\log(1/\varepsilon) / D$ for $\delta = D$ and $D \log(1/\varepsilon)$ for $\delta = -D$, for large $D$, small $\varepsilon$ and up to constants that depend on the initial $q$ and direction and on the teacher. If the initial $q$ and direction agree, the two starts compute the same function, and their times differ by a factor of the order $D^2$.
- **Theorem 3.3**: several students start with the same direction, at an angle of at most $\pi/3$ to the teacher, and with equal $q$ that add up to that of the teacher. If one has $\delta = D$ and all others have $\delta = -D$, with $D$ above a threshold that depends on their number, this one learns the teacher and the contribution of each other unit goes to zero. If all have the same $\delta$, they share the feature equally. Theorem 3.5 proves the first case for full-batch gradient descent on the population loss with small steps.
- **Remark A.2**: with an $\ell_2$ penalty of strength $\lambda$ on both layers, the balance is no longer conserved and becomes $\delta_t = \delta_0 \exp(-2 \lambda t)$. It keeps its sign, and the equation for the direction keeps its form. The slow time of the order $D$ for $\delta = -D$ survives only if $\lambda D$ is small.

## Limits

- The global theorems are for two-layer ReLU networks without biases, Gaussian inputs and a teacher of one unit (Remark A.5). For two teacher units there are experiments only (Section 4.3).
- Theorem 3.3 needs identical students at the start. For a start near that one, Theorem 3.4 proves which unit reaches the teacher first, and convergence is proved under further conditions (Theorem C.7).
- The loss is the population loss. Finite samples appear in experiments (Section 4.2).

> [!notation]
> - $a$ — the output weight of a unit.
> - $q$ — the output weight of a unit times the norm of its input weights.
> - $\delta$ — the balance of a unit: its squared output weight minus the squared norm of its input weights.
> - $D$ — the size of the balance of a unit, a positive number.
> - $\varepsilon$ — the distance from one that is allowed to the cosine of the angle.
