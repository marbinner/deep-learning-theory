---
type: paper
title: "How Many Bits Do Activation Crossings Reveal in ReLU Training?"
authors: [Jiaxuan Guo, Youran Sun, Jingxin Yang, Fritz B. Prinz]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.21363"
summary: "Counts the bits that replay the training of a two-layer ReLU network from the units that change their activation pattern, and shows that rescaled original units replay the run exactly on a finite set of inputs."
review: draft
---

## What it shows

- **Setting.** The network is $f(x)=\frac1m\sum_i a_i\max(w_i^\top x,0)$ without biases. Both layers are trained by full-batch gradient descent on the squared loss with learning rate $\eta m$. The training is a sequence of steps on one of two tasks, which share the inputs and differ in the labels, and the allowed sequences form a finite tree. A crossing unit is a unit whose activation pattern on the inputs changes in some step of some allowed sequence.
- **Lemma B.4** (selection within a fixed pattern). Let $E$ be the training inputs together with a finite set of further inputs, and let $\rho$ be the dimension of its span. Take the units that never cross on $E$ and share one nonzero activation pattern. Among them there are at least one and at most $N=(\rho+1)(\rho+2)/2$ units with positive coefficients $\gamma_i$, such that the weighted sum of their outer products $q_iq_i^\top$ equals the sum over the whole group. Here $q_i$ consists of $a_i$ and the projection of $w_i$ to the span. The same units and coefficients work at every step of every allowed sequence.
- **Why it holds.** At the start this is Carathéodory's theorem for convex cones. Units with one fixed pattern all go through the same linear map in a step, and the map acts on both sides of the equation in the same way.
- **Proposition B.5** (compressed replay). Keep all $C$ crossing units with $\gamma_i=1$, and the selected units of each of the $G$ nonempty groups. Multiply the whole vector $(a_i,w_i)$ of a kept unit by $\sqrt{M\gamma_i/m}$, where $M$ is the number of kept units. This network, with the factor $1/M$ in front of the sum and trained by the usual gradient steps with learning rate $\eta M$, has the same prediction as the wide one at every input in $E$ after every allowed sequence. If $C+GN>0$, its width is at most $\min\{m,\,C+GN\}$. Otherwise one unit is enough.
- **Theorem 1.** The start is rounded to a grid, and at most $k$ units of the rounded network cross. Then a message of $O((1+k)\log m)$ bits is enough to replay the predictions of the rounded network exactly after every allowed sequence, at a fixed number of training inputs, a fixed input dimension and a grid spacing that is not smaller than an inverse power of the width. The paper notes that this needs no analyticity, in contrast to [[wang2026universal]].

## Limits

- The equality holds on the finite set $E$, not at other inputs.
- The set of crossing units is defined by the runs themselves, so the kept units are known only after the runs on the tree are known. Crossings at the further inputs count as well, although the loss uses only the training inputs.
- The bound on the width is no saving when most units cross or when the number of patterns times $N$ exceeds $m$.
- The construction is for one hidden layer of ReLU units without biases, the squared loss and full-batch steps. The proof uses that scaling a unit by a positive number keeps its pattern.
- What is said here was read in version 1 on arXiv, of December 2026, the only one at the time: Sections 1 to 3 and Appendix B.3 completely, and the lower bounds (Theorem 2, Appendix C) only as they are stated in the main text.

> [!notation]
> - $a_i$ — the output weight of unit $i$.
> - $E$ — the training inputs and the further inputs at which the predictions are compared.
> - $\rho$ — the dimension of the span of $E$.
> - $N$ — the largest number of units kept in one group.
> - $q_i$ — the output weight of unit $i$ together with the projection of its input weights to the span of $E$.
> - $\gamma_i$ — the positive coefficient of the kept unit $i$.
> - $C$ — the number of crossing units.
> - $G$ — the number of nonempty groups of units that do not cross and share a nonzero pattern.
> - $M$ — the width of the compressed network.
