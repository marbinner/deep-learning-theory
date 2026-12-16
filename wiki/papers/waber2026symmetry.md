---
type: paper
title: "Symmetry-Aware Feature Learning: A Polynomial Separation for Multi-Index Models"
authors: ["Jivan Waber", "Vanessa Piccolo", "Yatin Dandi", "Florent Krzakala"]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.08420"
summary: "An r-fold sample-complexity separation for spherical online SGD on a cyclic multi-index teacher: weight tying and full-group augmentation match, while untied learning pays for every orbit direction."
review: draft
---

## What it shows

- The teacher has $r$ directions forming a cyclic orbit, $r = d^\delta$ with $0 < \delta < 1/2$, standard Gaussian inputs, and a polynomial link with information exponent $p_1 \ge 3$ (Theorem 3.2) or the pure quadratic Hermite link (Theorem 3.7). Three one-pass spherical online SGD procedures with correlation loss are compared: a tied convolutional student with one trainable weight ($\mathsf{T}$), an untied student with $s$ weights trained on full-group-augmented samples ($\mathsf{A}$), and the same untied student without augmentation ($\mathsf{U}$).
- Theorem 3.2: for $p_1 \ge 3$, weak directional recovery at a fixed level $\rho$ needs $\widetilde{\Theta}(d^{p-1})$ samples for $\mathsf{T}$ and $\mathsf{A}$, and $\widetilde{\Theta}(r d^{p-1})$ for $\mathsf{U}$, with prescribed step sizes $\eta_d^{\mathsf{T}} = \eta_d$, $\eta_d^{\mathsf{U}} = \sqrt{s/r}\,\eta_d$ and $\eta_d^{\mathsf{A}} = \sqrt{rs}\,\eta_d$, where $\eta_d = d^{-p/2}(\log d)^{-A}$. Corollary 3.5 extends this to weak coverage of every orbit direction when $s \ge (1+\varepsilon) r \log r$, at the same sample-complexity scales.
- Theorem 3.7: for the pure quadratic link $h_2$, weak subspace recovery needs of order $d$ samples up to logarithmic factors for $\mathsf{T}$ and $\mathsf{A}$, and of order $r d$ up to logarithmic factors for $\mathsf{U}$.
- The proof for $p_1 \ge 3$ is a two-phase mechanism: random initialization gives one leading correlation among the $r$ nearly orthogonal orbit directions, microscopic amplification widens the gap, and the selected overlap then grows to the recovery level while competitors stay small. For the quadratic link, the squared norm of the projection onto the teacher subspace grows multiplicatively. In the untied procedure the effective drift is smaller by a factor $r$ while the noise is smaller only by $\sqrt{r}$; group augmentation averages the stochastic gradient over the orbit and leaves the population objective unchanged.
- Figures 1 and 2 report a numerical illustration for the Hermite-4 link at $r = \sqrt{d}$: recovery times under the three procedures and the selection of one orbit direction in the population flow.

## Limits

- The matching lower bounds are non-escape bounds for the specified spherical SGD updates, learning rates and growing-rank regime; the paper says explicitly that they "do not assert optimality over alternative learning algorithms" (Section 4).
- The upper bounds cover weak recovery of a direction (or weak subspace recovery for the quadratic link) and, with enough width, weak coverage of the orbit; the conclusion states that strong recovery and vanishing prediction error remain open, as do general links of information exponent two, squared loss, partial-group augmentation and the range $d^{1/2} \lesssim r \ll d$.
- The input distribution is standard Gaussian, the teacher is the particular cyclic-orbit model above, and the learners are one-layer students trained by online spherical SGD with correlation loss; the paper does not prove a separation for deep networks, finite-sample batch training or other optimizers.
- The paper states a conjecture that the same separation persists for $d^{1/2} \lesssim r \ll d$, where the initial largest correlation need not remain dominant until weak recovery; it is a conjecture and is not proved here.

> [!notation]
> - $r$ — the number of directions in the cyclic orbit of the teacher.
> - $\delta$ — the exponent in $r=d^\delta$.
> - $p_1$ — the information exponent of the link; the source writes it `p`.
> - $s$ — the number of student weights.
> - $\mathsf{T}$, $\mathsf{U}$, $\mathsf{A}$ — labels of the tied, untied and augmented procedures.
> - $\rho$ — the weak-recovery level.
> - $A$ — the logarithmic factor in the reference step size.
> - $\varepsilon$ — the positive constant in the width condition $s\ge(1+\varepsilon)r\log r$.
> - $h_2$ — the normalized quadratic Hermite link.
