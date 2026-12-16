---
type: paper
title: "Continuous Specialization Transition in the Soft Committee Machine with ReLU Activation"
authors: [Assem Afanah, Bernd Rosenow]
year: 2026
venue: "arXiv preprint arXiv:2603.20010"
arxiv: "2603.20010"
summary: "A quenched replica-symmetric calculation of the ReLU soft committee machine as the dimension and the width grow with their ratio tending to zero: the specialization transition is continuous."
review: draft
---

## What it shows

The source writes the input dimension `N`, the number of hidden units `K`, the number of training examples `P`, the scaled training-set size `alpha = P/(NK)` and the inverse training temperature `beta`. This wiki reserves `$K$` for a kernel, so the number of hidden units is written out in words wherever a formula would otherwise carry it.

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $P$ — the number of training examples.
> - $\beta$ — the inverse training temperature.
> - $\alpha$ — the training-set size scaled by the number of weights, $\alpha = P/(NK)$.

- The quenched free energy of the soft committee machine with ReLU activation, computed by the replica method within a replica-symmetric and site-symmetric ansatz, in the limit $N \to \infty$, $K \to \infty$ with $K/N \to 0$; the generalization error is a function of the scaled training-set size $\alpha = P/(NK)$ and the inverse training temperature $\beta$.
- The system has an unspecialized symmetric phase and a specialized phase separated by a continuous transition at a critical value $\alpha_{\mathrm{c}}(\beta)$: near the transition the specialization order parameter scales as the square root of the distance to the transition, and the critical training-set size decreases with $\beta$ to a zero-temperature limit near $0.57$.
- Below the transition the generalization error sits on a plateau at $\frac{1}{4} - \frac{1}{2\pi}$; in the high-temperature limit the quenched free energy reduces to the annealed result, with the transition at $\alpha\beta \approx 2\pi$.
- In the asymptotic regime of large $\alpha$ the generalization error decays as $1/(2\alpha\beta)$.

## Limits

- The calculation is replica symmetric and does not settle the stability of that symmetry; it is an equilibrium description and says nothing about training dynamics.
- The limits take the width to infinity with its ratio to the input dimension tending to zero, so the result says nothing about fixed proportions of width to dimension, which [[afanah2026annealed]] treats in the annealed approximation.

## Where it appears

- The paper computes the order of the specialization transition of the ReLU soft committee machine within a replica-symmetric ansatz whose stability it does not test, confirming the continuous transition that [[oostwal2020specialization]] found, and contrasting with the first-order transition of the sigmoidal activation.

