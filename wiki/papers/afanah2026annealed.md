---
type: paper
title: "Unified Description of Learning Dynamics in the Soft Committee Machine from Finite to Ultra-Wide Regimes"
authors: [Assem Afanah, Bernd Rosenow]
year: 2025
venue: "arXiv preprint arXiv:2512.16556"
arxiv: "2512.16556"
summary: "An annealed study of the ReLU soft committee machine from K much less than N up to K >= N: the specialization transition at alpha_c ~= 2 pi disappears once the teacher-to-input ratio is finite."
review: draft
---

## What it shows

The source writes the input dimension `N`, the number of student hidden units `K`, the number of teacher hidden units `M`, the ratio `gamma = M/N` and the load `alpha` of training samples per adjustable weight. This wiki reserves `$K$` for a kernel, so the number of hidden units is written out in words wherever a formula would otherwise carry it.

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $\gamma$ — the ratio of teacher hidden units to input dimension, $\gamma = M/N$.
> - $\alpha$ — the load: the number of training samples per adjustable weight.

- A reduced set of macroscopic order parameters for the ReLU soft committee machine — a student with $N$ input units and $K$ hidden units learning a teacher with $M$ hidden units — that is valid from the conventional regime $K \ll N$ to the ultra-wide limit $K \geq N$, computed in the annealed approximation, as long as the number of teacher hidden units satisfies $M \ll N$.
- For a small ratio $\gamma = M/N$ of teacher units to input dimension, the generalization error shows a continuous transition from an unspecialized, permutation-symmetric state to a specialized state at $\alpha_{\mathrm{c}} \approx 2\pi$, with a well-defined symmetric plateau only when $K$ grows without bound; for finite $K$ the corrections of order $1/K$ produce a smooth decrease within the symmetric phase while keeping a kink at the transition.
- For finite $\gamma = M/N$ the sharp transition disappears altogether: the generalization error decreases continuously with the dataset size after an initial drop, and at $\gamma = 1$ it settles immediately at the lowest plateau value, independent of $\alpha$.
- The learning curves are computed numerically at sizes up to $N = 10^{12}$ inputs and $M = 10^6$ teacher units; in the asymptotic limit the error scales as $1/\alpha$ independently of $\gamma$ and $K$.

## Limits

- The calculation is annealed, exact only in the high-temperature limit; the authors name the quenched analysis as a possible extension.
- Every result holds under the standing condition $M \ll N$ on the number of teacher units, which the authors repeat in the conclusion.
- The control parameter $\alpha$ counts training samples per adjustable weight, and the finding is about the ratio $\gamma = M/N$ of teacher units to input dimension, not about the scaling of a transition width with the input dimension at fixed proportions.

## Where it appears

- This wiki places the paper between the two: it is the finite-proportions companion of the quenched study [[afanah2026continuous]], which postdates it and cites it, and of the committee machine results of [[aubin2019committee]], which it does not cite — where those hold the width much smaller than the input dimension, it shows what happens when the proportions are held fixed, the transition disappearing as the ratio grows.

