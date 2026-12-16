---
type: paper
title: "Hidden Unit Specialization in Layered Neural Networks: ReLU vs. Sigmoidal Activation"
authors: [Elisa Oostwal, Michiel Straat, Michael Biehl]
year: 2021
venue: "Physica A: Statistical Mechanics and its Applications 564, 125517"
arxiv: "1910.07476"
doi: 10.1016/j.physa.2020.125517
summary: "Hidden-unit specialization in shallow teacher-student networks: the transition is discontinuous for sigmoidal units with K >= 3 and continuous for ReLU units of every width."
review: draft
---

## What it shows

The source writes the input dimension `N`, the number of hidden units `K`, the number of training examples `P` and the inverse training temperature `beta`; the load is `alpha = beta P / (K N)`. This wiki reserves `$K$` for a kernel and `$R$` and `$S$` for the risk and the training sample, so the number of hidden units and the overlaps are written out in words wherever a formula would otherwise carry them.

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $P$ — the number of training examples.
> - $\beta$ — the inverse training temperature.
> - $\alpha$ — the training-set size scaled by the number of weights, $\alpha = \beta P / (K N)$.
> - $\varepsilon_g$ — the generalization error.
> - $g$ — the activation function of the hidden units.

- In shallow teacher-student networks of $K$ hidden units trained on examples at a rate $\alpha = \beta P / (K N)$ per weight, the hidden units specialize at a critical training-set size, and the order of that transition depends on the activation.
- With sigmoidal activation the transition is discontinuous (first order) for $K \geq 3$: specialized configurations co-exist with states of poor performance even for very large training sets. For $K = 2$ the transition is at $\alpha_{\mathrm{c}}(2) \approx 23.7$ and is continuous, with $|R - S|$ growing like the square root of the distance to the transition.
- With ReLU activation the transition is continuous for every $K$: for $K = 2$ at $\alpha_{\mathrm{c}}(2) \approx 6.1$ and for $K = 10$ at $\alpha_{\mathrm{c}}(10) \approx 6.2$, and at $\alpha_{\mathrm{c}}(K \to \infty) = 2\pi \approx 6.28$, from a plateau at $\varepsilon_g = \frac{1}{4} - \frac{1}{2\pi} \approx 0.091$.
- The high-temperature limit of the calculation, $N \to \infty$ with $\beta \to 0$ and $P = \widetilde{\alpha} K N$ examples, makes training and generalization error effectively identical; Monte Carlo simulations at $N = 50$, $K = 4$ and $\beta = 1$ agree qualitatively with the theory.

## Limits

- The results are a replica calculation in the high-temperature limit, checked against simulations of small systems ($N = 50$); no finite-size scaling of the transition width in the input dimension is computed.
- The training-set size is counted per weight, $\alpha = \beta P / (K N)$, so the transition location moves with the architecture's proportions, unlike the sample complexity per input dimension of [[aubin2019committee]].

## Where it appears

- This wiki places the paper beside the committee machine results of [[aubin2019committee]], which it does not cite: it shows the order of the specialization transition is a property of the activation, and the annealed follow-up of [[afanah2026annealed]], which cites neither paper, shows the transition disappears once the ratio of teacher units to input dimension is finite, leaving the limit of a small such ratio that the present paper computes in.

